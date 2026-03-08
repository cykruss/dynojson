# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-03-07

### Added

- **Parquet output support** (feature-gated behind `parquet`): Convert JSON or DynamoDB JSON directly to Apache Parquet files. Available in both the Rust crate and Python package.
  - `to_parquet()`: Convert a JSON array (string or list of dicts) to a Parquet file.
  - `unmarshall_to_parquet()`: Unmarshall a DynamoDB JSON file and write as Parquet.
  - `unmarshall_dir_to_parquet()`: Batch-process a directory of DynamoDB JSON files into a single Parquet file.
- **Auto-inferred schema**: Arrow schema is automatically inferred from JSON data with all fields made nullable for DynamoDB's heterogeneous key sets.
- **Column selection**: Optional `columns` parameter to project only specific columns into Parquet output.
- **Column type specification**: `column_specs` parameter accepts `"name:type"` DSL strings (e.g., `"age:int64"`, `"tags:list<string>"`) for column selection with type overrides. Supported types: `string`/`utf8`, `int32`, `int64`, `float32`/`float`, `float64`/`double`, `bool`/`boolean`, `binary`, `list<T>`.
- **Configurable flattening**: `flatten` option to flatten nested JSON maps into dot-separated column names, with configurable `flatten_depth`, `flatten_separator`, and `flatten_arrays` options.
- **Compression options**: Supports `snappy` (default), `gzip`, `zstd`, `lz4`, and `none` compression codecs.
- **Configurable batch size**: `batch_size` parameter controls rows per internal RecordBatch (default: 8192).
- **Criterion benchmarks** for Parquet output (`benches/parquet_bench.rs`): flat/nested records at various sizes, flatten, column projection.
- Rust public API: `write_parquet()`, `write_parquet_bytes()`, `ParquetOptions`, `FlattenOptions`, `ColumnSpec`, `parse_column_spec()`, `flatten_json()`.

### Changed

- CI: Added `cargo clippy` and `cargo test` with `--features parquet`.
- README: Added Parquet output documentation (Rust/Python examples, options table, column specs, flattening), API documentation section, updated project structure.
- Python wheels now include Parquet support by default.

## [0.2.0] - 2026-02-28

### Added

- **File-based processing**: `marshall_file()` and `unmarshall_file()` read JSON files directly in Rust, bypassing Python-Rust FFI overhead. Optional `output_path` writes results to a file; optional `get` extracts a property before processing.
- **Directory batch processing**: `marshall_dir()` and `unmarshall_dir()` process all `.json` files in a directory with Rayon parallelism. Supports mirror mode (1:1 output files) and merge mode (single JSON array output).
- Pure Python baseline and file-based paths in benchmark script for honest performance comparison.

### Changed

- CI: Added Rust build caching (`Swatinem/rust-cache@v2`), reduced Python matrix on push-to-main, debug builds for test runs.
- Expanded benchmark script with 5 comparison paths (pure Python, string, dict, file→dict, file→file).

## [0.1.2] - 2026-02-28

### Added

- **Dict/list input support**: `marshall()`, `unmarshall()`, and `get_property()` now accept Python dicts and lists directly, in addition to JSON strings. Return type matches the input type (str in → str out, dict in → dict out).
- **Benchmark script** (`benchmarks/bench_marshall.py`): Compares string vs dict path performance across small, medium, and large payloads.
- **Python 3.14 support**: Added to CI matrix and pyproject classifiers.

### Changed

- Updated README with dict API examples and benchmark results.

## [0.1.1] - 2026-02-20

### Fixed

- Fixed CI wheel build failure on x86_64 targets.
- Fixed `maturin develop` in CI requiring a virtual environment.
- Fixed `cargo fmt` formatting issues.
- Fixed Python 3.9 compatibility (`str | None` syntax) — dropped 3.9, minimum is now Python 3.10.

## [0.1.0] - 2026-02-20

### Added

- **Marshall**: Convert regular JSON to DynamoDB JSON format (`S`, `N`, `BOOL`, `NULL`, `L`, `M`).
- **Unmarshall**: Convert DynamoDB JSON back to regular JSON. Supports all 10 DynamoDB type descriptors: `S`, `N`, `B`, `BOOL`, `NULL`, `L`, `M`, `SS`, `NS`, `BS`.
- **Property extraction**: Dot-path property access with wildcard (`*`) support for arrays.
- **Python bindings** via PyO3 — `marshall()`, `unmarshall()`, `get_property()`.
- **CLI** (`dynojson`) with `marshall`/`m` and `unmarshall`/`u` commands, `-g` property path option, stdin/file/string input.
- **Parallel processing** with Rayon for top-level arrays and objects.
- Multi-platform wheels: Linux (x86_64, aarch64), macOS (Apple Silicon), Windows (x86_64).
- Published to both [PyPI](https://pypi.org/project/dynojson/) and [crates.io](https://crates.io/crates/dynojson).

[Unreleased]: https://github.com/cykruss/dynojson/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/cykruss/dynojson/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/cykruss/dynojson/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/cykruss/dynojson/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/cykruss/dynojson/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/cykruss/dynojson/releases/tag/v0.1.0
