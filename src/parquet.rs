//! Convert JSON records to Apache Parquet format.
//!
//! This module provides a configurable pipeline for writing `serde_json::Value`
//! arrays to Parquet files with automatic schema inference, optional column
//! projection, type overrides, and nested-map flattening.
//!
//! # Feature gate
//!
//! This module is only available when the `parquet` feature is enabled:
//!
//! ```toml
//! dynojson = { version = "0.3", features = ["parquet"] }
//! ```
//!
//! # Example
//!
//! ```rust,no_run
//! use dynojson::parquet::{write_parquet, ParquetOptions};
//! use serde_json::json;
//! use std::path::Path;
//!
//! let records = vec![
//!     json!({"name": "Alice", "age": 30}),
//!     json!({"name": "Bob", "age": 25}),
//! ];
//! write_parquet(&records, Path::new("output.parquet"), &ParquetOptions::default()).unwrap();
//! ```

use std::io::{Cursor, Seek, Write};
use std::path::Path;
use std::sync::Arc;

use arrow_json::ReaderBuilder;
use arrow_schema::{DataType, Field, Fields, Schema, SchemaRef};
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;
use serde_json::{Map, Value};

use crate::error::{DynoError, Result};

// ── Public types ──────────────────────────────────────────────────────────

/// Options controlling Parquet output.
///
/// All fields have sensible defaults via [`Default`].
#[derive(Debug, Clone)]
pub struct ParquetOptions {
    /// Compression codec applied to every column (default: Snappy).
    pub compression: Compression,
    /// Maximum number of rows per Arrow `RecordBatch` (default: 8192).
    pub batch_size: usize,
    /// Phase 2 — keep only these columns in the output (default: all).
    /// Unknown column names are silently ignored.
    pub columns: Option<Vec<String>>,
    /// Phase 3 — column names with optional type overrides.
    /// When set, supersedes [`columns`](Self::columns).
    pub column_specs: Option<Vec<ColumnSpec>>,
    /// Phase 4 — flatten nested JSON maps before conversion.
    /// `None` disables flattening (default).
    pub flatten: Option<FlattenOptions>,
}

impl Default for ParquetOptions {
    fn default() -> Self {
        Self {
            compression: Compression::SNAPPY,
            batch_size: 8192,
            columns: None,
            column_specs: None,
            flatten: None,
        }
    }
}

/// Options controlling JSON flattening behaviour.
///
/// See [`flatten_json`] for details.
#[derive(Debug, Clone)]
pub struct FlattenOptions {
    /// Maximum nesting depth to flatten. `None` means unlimited.
    /// `Some(1)` flattens only the top-level map keys.
    pub max_depth: Option<usize>,
    /// Separator inserted between parent and child key names (default: `"."`).
    pub separator: String,
    /// When `true` (default), arrays are preserved as Arrow `List` columns.
    /// When `false`, array elements are flattened with index suffixes
    /// (e.g. `tags.0`, `tags.1`).
    pub preserve_arrays: bool,
}

impl Default for FlattenOptions {
    fn default() -> Self {
        Self {
            max_depth: None,
            separator: ".".to_string(),
            preserve_arrays: true,
        }
    }
}

/// A parsed column specification with an optional Arrow type override.
///
/// Created via [`parse_column_spec`].
#[derive(Debug, Clone)]
pub struct ColumnSpec {
    /// Column name.
    pub name: String,
    /// If `Some`, the inferred type is overridden with this Arrow type.
    /// If `None`, the inferred type is preserved.
    pub data_type: Option<DataType>,
}

// ── Public API ────────────────────────────────────────────────────────────

/// Write JSON records to a Parquet file on disk.
///
/// `records` must be an array of JSON objects. Each object becomes one row.
///
/// # Errors
///
/// Returns [`DynoError::NotAnArrayOfObjects`] if `records` is empty,
/// and propagates Arrow/Parquet errors from the conversion pipeline.
pub fn write_parquet(records: &[Value], output: &Path, options: &ParquetOptions) -> Result<()> {
    let file = std::fs::File::create(output).map_err(|e| DynoError::ParquetError(e.to_string()))?;
    let buf = std::io::BufWriter::new(file);
    write_parquet_impl(records, buf, options)
}

/// Write JSON records to an in-memory Parquet buffer.
///
/// Useful for returning Parquet bytes directly (e.g. from Python bindings).
pub fn write_parquet_bytes(records: &[Value], options: &ParquetOptions) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    let cursor = Cursor::new(&mut buf);
    write_parquet_impl(records, cursor, options)?;
    Ok(buf)
}

/// Parse a `"name:type"` specification string into a [`ColumnSpec`].
///
/// If no colon is present, the entire string is treated as a column name with
/// no type override. Supported type names:
///
/// | Spec string | Arrow type |
/// |---|---|
/// | `string`, `utf8` | `Utf8` |
/// | `int32` | `Int32` |
/// | `int64` | `Int64` |
/// | `float32`, `float` | `Float32` |
/// | `float64`, `double` | `Float64` |
/// | `bool`, `boolean` | `Boolean` |
/// | `binary` | `Binary` |
/// | `list<T>` | `List` of inner type `T` |
pub fn parse_column_spec(spec: &str) -> Result<ColumnSpec> {
    let spec = spec.trim();
    match spec.split_once(':') {
        None => Ok(ColumnSpec {
            name: spec.to_string(),
            data_type: None,
        }),
        Some((name, type_str)) => {
            let name = name.trim().to_string();
            let data_type = Some(parse_type_dsl(type_str.trim())?);
            Ok(ColumnSpec { name, data_type })
        }
    }
}

/// Flatten nested JSON objects into dot-separated (or custom-separated) keys.
///
/// Arrays are preserved by default; set [`FlattenOptions::preserve_arrays`] to
/// `false` to flatten them with index suffixes (e.g. `tags.0`, `tags.1`).
///
/// # Example
///
/// ```rust
/// use dynojson::parquet::{flatten_json, FlattenOptions};
/// use serde_json::json;
///
/// let input = json!({"profile": {"bio": "Engineer", "age": 30}});
/// let flat = flatten_json(&input, &FlattenOptions::default());
/// assert_eq!(flat, json!({"profile.bio": "Engineer", "profile.age": 30}));
/// ```
pub fn flatten_json(value: &Value, options: &FlattenOptions) -> Value {
    match value {
        Value::Object(map) => {
            let mut output = Map::new();
            for (k, v) in map {
                flatten_into(k, v, &mut output, options, 0);
            }
            Value::Object(output)
        }
        other => other.clone(),
    }
}

// ── Internal pipeline ─────────────────────────────────────────────────────

/// Core implementation shared by [`write_parquet`] and [`write_parquet_bytes`].
fn write_parquet_impl<W: Write + Send>(
    records: &[Value],
    writer: W,
    options: &ParquetOptions,
) -> Result<()> {
    if records.is_empty() {
        return write_empty_parquet(writer, options);
    }

    // Phase 4: optionally flatten nested maps.
    let records = match &options.flatten {
        Some(flat_opts) => records
            .iter()
            .map(|r| flatten_json(r, flat_opts))
            .collect::<Vec<_>>(),
        None => records.to_vec(),
    };

    // Convert to NDJSON for arrow-json ingestion.
    let mut ndjson = values_to_ndjson(&records)?;

    // Infer schema from the data.
    let schema = infer_schema(&mut ndjson)?;

    // Make all fields nullable (DynamoDB items have heterogeneous keys).
    let schema = make_all_nullable(&schema);

    // Phase 3 supersedes Phase 2 when both are set.
    let schema = if let Some(specs) = &options.column_specs {
        apply_column_specs(&schema, specs)?
    } else if let Some(cols) = &options.columns {
        project_schema(&schema, cols)
    } else {
        schema
    };

    let schema_ref = Arc::new(schema);

    // Seek back to start for reading.
    ndjson
        .rewind()
        .map_err(|e| DynoError::ArrowError(e.to_string()))?;

    // Stream NDJSON → RecordBatches → Parquet.
    let props = WriterProperties::builder()
        .set_compression(options.compression)
        .build();
    read_and_write_batches(ndjson, writer, schema_ref, options.batch_size, props)
}

/// Write an empty Parquet file (no rows, empty schema).
fn write_empty_parquet<W: Write + Send>(writer: W, options: &ParquetOptions) -> Result<()> {
    let schema = Arc::new(Schema::empty());
    let props = WriterProperties::builder()
        .set_compression(options.compression)
        .build();
    let w = ArrowWriter::try_new(writer, schema, Some(props))?;
    w.close()?;
    Ok(())
}

/// Serialize JSON values as newline-delimited JSON in a seekable buffer.
fn values_to_ndjson(records: &[Value]) -> Result<Cursor<Vec<u8>>> {
    let mut buf = Vec::with_capacity(records.len() * 128);
    for record in records {
        serde_json::to_writer(&mut buf, record)
            .map_err(|e| DynoError::ArrowError(e.to_string()))?;
        buf.push(b'\n');
    }
    Ok(Cursor::new(buf))
}

/// Infer an Arrow schema from NDJSON, scanning all rows.
fn infer_schema(ndjson: &mut Cursor<Vec<u8>>) -> Result<Schema> {
    let (schema, _bytes_read) = arrow_json::reader::infer_json_schema_from_seekable(ndjson, None)?;
    Ok(schema)
}

/// Recursively set all fields in a schema to nullable.
fn make_all_nullable(schema: &Schema) -> Schema {
    let fields: Vec<Field> = schema
        .fields()
        .iter()
        .map(|f| make_field_nullable(f))
        .collect();
    Schema::new(fields)
}

/// Make a single field nullable, recursing into nested types.
fn make_field_nullable(field: &Field) -> Field {
    let dt = match field.data_type() {
        DataType::Struct(fields) => {
            let nullable_fields: Vec<Field> =
                fields.iter().map(|f| make_field_nullable(f)).collect();
            DataType::Struct(Fields::from(nullable_fields))
        }
        DataType::List(inner) => DataType::List(Arc::new(make_field_nullable(inner))),
        DataType::LargeList(inner) => DataType::LargeList(Arc::new(make_field_nullable(inner))),
        other => other.clone(),
    };
    Field::new(field.name(), dt, true)
}

/// Read NDJSON with a given schema and stream directly into a Parquet writer.
fn read_and_write_batches<W: Write + Send>(
    ndjson: Cursor<Vec<u8>>,
    writer: W,
    schema: SchemaRef,
    batch_size: usize,
    props: WriterProperties,
) -> Result<()> {
    let reader = ReaderBuilder::new(schema.clone())
        .with_batch_size(batch_size)
        .build(std::io::BufReader::new(ndjson))?;

    let mut w = ArrowWriter::try_new(writer, schema, Some(props))?;
    for batch in reader {
        w.write(&batch?)?;
    }
    w.close()?;
    Ok(())
}

// ── Phase 2: Column projection ───────────────────────────────────────────

/// Keep only the named columns from the schema.
/// Unknown column names are silently ignored. Order follows the original schema.
fn project_schema(schema: &Schema, columns: &[String]) -> Schema {
    let fields: Vec<Field> = schema
        .fields()
        .iter()
        .filter(|f| columns.iter().any(|c| c == f.name()))
        .map(|f| f.as_ref().clone())
        .collect();
    Schema::new(fields)
}

// ── Phase 3: Column type specification ───────────────────────────────────

/// Parse a type DSL string into an Arrow `DataType`.
fn parse_type_dsl(type_str: &str) -> Result<DataType> {
    let t = type_str.to_lowercase();
    let t = t.trim();

    // Handle list<T> pattern.
    if let Some(inner) = t.strip_prefix("list<").and_then(|s| s.strip_suffix('>')) {
        let inner_type = parse_type_dsl(inner)?;
        return Ok(DataType::List(Arc::new(Field::new(
            "item", inner_type, true,
        ))));
    }

    match t {
        "string" | "utf8" => Ok(DataType::Utf8),
        "int32" => Ok(DataType::Int32),
        "int64" => Ok(DataType::Int64),
        "float32" | "float" => Ok(DataType::Float32),
        "float64" | "double" => Ok(DataType::Float64),
        "bool" | "boolean" => Ok(DataType::Boolean),
        "binary" => Ok(DataType::Binary),
        _ => Err(DynoError::InvalidColumnSpec {
            spec: type_str.to_string(),
        }),
    }
}

/// Apply column specs to a schema: project + optionally override types.
fn apply_column_specs(schema: &Schema, specs: &[ColumnSpec]) -> Result<Schema> {
    let mut fields = Vec::with_capacity(specs.len());
    for spec in specs {
        // Find the field in the inferred schema.
        let base = schema.column_with_name(&spec.name).map(|(_, f)| f);
        let field = match (&spec.data_type, base) {
            // Type override provided — use it.
            (Some(dt), _) => Field::new(&spec.name, dt.clone(), true),
            // No override, found in schema — keep inferred type.
            (None, Some(f)) => f.clone(),
            // No override, not found — skip silently.
            (None, None) => continue,
        };
        fields.push(field);
    }
    Ok(Schema::new(fields))
}

// ── Phase 4: Flatten ─────────────────────────────────────────────────────

/// Recursive flattening helper.
fn flatten_into(
    prefix: &str,
    value: &Value,
    output: &mut Map<String, Value>,
    options: &FlattenOptions,
    current_depth: usize,
) {
    let at_max_depth = options.max_depth.is_some_and(|max| current_depth >= max);

    match value {
        Value::Object(map) if !at_max_depth => {
            for (k, v) in map {
                let new_key = format!("{}{}{}", prefix, options.separator, k);
                flatten_into(&new_key, v, output, options, current_depth + 1);
            }
        }
        Value::Array(arr) if !options.preserve_arrays && !at_max_depth => {
            for (i, v) in arr.iter().enumerate() {
                let new_key = format!("{}{}{}", prefix, options.separator, i);
                flatten_into(&new_key, v, output, options, current_depth + 1);
            }
        }
        _ => {
            output.insert(prefix.to_string(), value.clone());
        }
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Helper: write records to an in-memory buffer and read back row count
    /// and number of leaf columns.
    fn write_and_read_info(records: &[Value], options: &ParquetOptions) -> (i64, usize) {
        let bytes = write_parquet_bytes(records, options).expect("write_parquet_bytes failed");
        let reader = parquet::file::reader::SerializedFileReader::new(bytes::Bytes::from(bytes))
            .expect("reader failed");
        use parquet::file::reader::FileReader;
        let meta = reader.metadata();
        let num_rows = meta.file_metadata().num_rows();
        let num_columns = meta.file_metadata().schema_descr().num_columns();
        (num_rows, num_columns)
    }

    // ── Phase 1: auto-inferred schema ────────────────────────────────

    #[test]
    fn write_and_read_basic() {
        let records = vec![
            json!({"name": "Alice", "age": 30}),
            json!({"name": "Bob", "age": 25}),
            json!({"name": "Charlie", "age": 35}),
        ];
        let (num_rows, _num_cols) = write_and_read_info(&records, &ParquetOptions::default());
        assert_eq!(num_rows, 3);
    }

    #[test]
    fn empty_input() {
        let bytes =
            write_parquet_bytes(&[], &ParquetOptions::default()).expect("empty should succeed");
        assert!(!bytes.is_empty(), "should produce a valid (empty) Parquet");
    }

    #[test]
    fn nullable_missing_keys() {
        let records = vec![json!({"a": 1, "b": "x"}), json!({"a": 2, "c": true})];
        let (num_rows, _) = write_and_read_info(&records, &ParquetOptions::default());
        assert_eq!(num_rows, 2);
    }

    #[test]
    fn nested_objects() {
        let records = vec![
            json!({"user": {"name": "Alice", "age": 30}}),
            json!({"user": {"name": "Bob", "age": 25}}),
        ];
        let (num_rows, _) = write_and_read_info(&records, &ParquetOptions::default());
        assert_eq!(num_rows, 2);
    }

    #[test]
    fn compression_options() {
        let records = vec![json!({"x": 1}), json!({"x": 2})];
        for comp in [Compression::UNCOMPRESSED, Compression::SNAPPY] {
            let opts = ParquetOptions {
                compression: comp,
                ..Default::default()
            };
            let bytes = write_parquet_bytes(&records, &opts).expect("compression should work");
            assert!(!bytes.is_empty());
        }
    }

    #[test]
    fn batch_size_option() {
        let records: Vec<Value> = (0..100).map(|i| json!({"i": i})).collect();
        let opts = ParquetOptions {
            batch_size: 10,
            ..Default::default()
        };
        let (num_rows, _) = write_and_read_info(&records, &opts);
        assert_eq!(num_rows, 100);
    }

    // ── Phase 2: column projection ───────────────────────────────────

    #[test]
    fn column_projection() {
        let records = vec![
            json!({"a": 1, "b": 2, "c": 3}),
            json!({"a": 4, "b": 5, "c": 6}),
        ];
        let opts = ParquetOptions {
            columns: Some(vec!["a".into(), "c".into()]),
            ..Default::default()
        };
        let (num_rows, num_cols) = write_and_read_info(&records, &opts);
        assert_eq!(num_rows, 2);
        assert_eq!(num_cols, 2);
    }

    #[test]
    fn projection_unknown_column() {
        let records = vec![json!({"a": 1, "b": 2})];
        let opts = ParquetOptions {
            columns: Some(vec!["a".into(), "nonexistent".into()]),
            ..Default::default()
        };
        let (_, num_cols) = write_and_read_info(&records, &opts);
        assert_eq!(num_cols, 1);
    }

    // ── Phase 3: column type specification ───────────────────────────

    #[test]
    fn parse_column_spec_name_only() {
        let spec = parse_column_spec("age").unwrap();
        assert_eq!(spec.name, "age");
        assert!(spec.data_type.is_none());
    }

    #[test]
    fn parse_column_spec_with_type() {
        let spec = parse_column_spec("age:int64").unwrap();
        assert_eq!(spec.name, "age");
        assert_eq!(spec.data_type, Some(DataType::Int64));
    }

    #[test]
    fn parse_column_spec_list_type() {
        let spec = parse_column_spec("tags:list<string>").unwrap();
        assert_eq!(spec.name, "tags");
        assert!(matches!(spec.data_type, Some(DataType::List(_))));
    }

    #[test]
    fn parse_column_spec_all_types() {
        let cases = vec![
            ("a:string", DataType::Utf8),
            ("a:utf8", DataType::Utf8),
            ("a:int32", DataType::Int32),
            ("a:int64", DataType::Int64),
            ("a:float32", DataType::Float32),
            ("a:float", DataType::Float32),
            ("a:float64", DataType::Float64),
            ("a:double", DataType::Float64),
            ("a:bool", DataType::Boolean),
            ("a:boolean", DataType::Boolean),
            ("a:binary", DataType::Binary),
        ];
        for (spec_str, expected) in cases {
            let spec = parse_column_spec(spec_str).unwrap();
            assert_eq!(spec.data_type, Some(expected), "failed for {spec_str}");
        }
    }

    #[test]
    fn invalid_spec_error() {
        let result = parse_column_spec("a:unknown_type");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("Invalid column type"));
    }

    #[test]
    fn type_override_compatible() {
        // Override int64 → int32 (compatible coercion).
        let records = vec![json!({"age": 30, "name": "Alice"})];
        let opts = ParquetOptions {
            column_specs: Some(vec![
                parse_column_spec("age:int32").unwrap(),
                parse_column_spec("name").unwrap(),
            ]),
            ..Default::default()
        };
        let (num_rows, num_cols) = write_and_read_info(&records, &opts);
        assert_eq!(num_rows, 1);
        assert_eq!(num_cols, 2);
    }

    #[test]
    fn type_override_projection() {
        // column_specs acts as projection — only selected columns appear.
        let records = vec![json!({"a": 1, "b": 2, "c": 3})];
        let opts = ParquetOptions {
            column_specs: Some(vec![parse_column_spec("a").unwrap()]),
            ..Default::default()
        };
        let (num_rows, num_cols) = write_and_read_info(&records, &opts);
        assert_eq!(num_rows, 1);
        assert_eq!(num_cols, 1);
    }

    // ── Phase 4: flatten ─────────────────────────────────────────────

    #[test]
    fn flatten_simple() {
        let input = json!({"a": {"b": 1}});
        let result = flatten_json(&input, &FlattenOptions::default());
        assert_eq!(result, json!({"a.b": 1}));
    }

    #[test]
    fn flatten_preserves_arrays() {
        let input = json!({"tags": ["a", "b", "c"]});
        let result = flatten_json(&input, &FlattenOptions::default());
        assert_eq!(result, json!({"tags": ["a", "b", "c"]}));
    }

    #[test]
    fn flatten_arrays_disabled() {
        let input = json!({"tags": ["a", "b"]});
        let opts = FlattenOptions {
            preserve_arrays: false,
            ..Default::default()
        };
        let result = flatten_json(&input, &opts);
        assert_eq!(result, json!({"tags.0": "a", "tags.1": "b"}));
    }

    #[test]
    fn flatten_max_depth() {
        let input = json!({"a": {"b": {"c": 1}}});
        let opts = FlattenOptions {
            max_depth: Some(1),
            ..Default::default()
        };
        let result = flatten_json(&input, &opts);
        // Only one level of flattening: "a.b" stays as an object.
        assert_eq!(result, json!({"a.b": {"c": 1}}));
    }

    #[test]
    fn flatten_unlimited_depth() {
        let input = json!({"a": {"b": {"c": {"d": 1}}}});
        let result = flatten_json(&input, &FlattenOptions::default());
        assert_eq!(result, json!({"a.b.c.d": 1}));
    }

    #[test]
    fn flatten_custom_separator() {
        let input = json!({"a": {"b": 1}});
        let opts = FlattenOptions {
            separator: "__".to_string(),
            ..Default::default()
        };
        let result = flatten_json(&input, &opts);
        assert_eq!(result, json!({"a__b": 1}));
    }

    #[test]
    fn flatten_with_parquet() {
        let records = vec![
            json!({"user": {"name": "Alice", "age": 30}}),
            json!({"user": {"name": "Bob", "age": 25}}),
        ];
        let opts = ParquetOptions {
            flatten: Some(FlattenOptions::default()),
            ..Default::default()
        };
        let (num_rows, num_cols) = write_and_read_info(&records, &opts);
        assert_eq!(num_rows, 2);
        // After flattening, columns should be "user.name" and "user.age".
        assert_eq!(num_cols, 2);
    }

    // ── File output ──────────────────────────────────────────────────

    #[test]
    fn write_to_file() {
        let records = vec![json!({"x": 1}), json!({"x": 2})];
        let dir = std::env::temp_dir().join("dynojson_test_parquet");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test_output.parquet");
        write_parquet(&records, &path, &ParquetOptions::default()).unwrap();
        assert!(path.exists());
        let meta = std::fs::metadata(&path).unwrap();
        assert!(meta.len() > 0);
        std::fs::remove_dir_all(&dir).ok();
    }
}
