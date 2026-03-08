# dynojson

[![CI](https://github.com/cykruss/dynojson/actions/workflows/CI.yml/badge.svg)](https://github.com/cykruss/dynojson/actions/workflows/CI.yml)
[![PyPI](https://img.shields.io/pypi/v/dynojson)](https://pypi.org/project/dynojson/)
[![crates.io](https://img.shields.io/crates/v/dynojson)](https://crates.io/crates/dynojson)
[![Python](https://img.shields.io/pypi/pyversions/dynojson)](https://pypi.org/project/dynojson/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Marshall / unmarshall JSON to and from DynamoDB JSON format** — a fast Python library backed by Rust.

Convert between regular JSON and [DynamoDB JSON format](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/Programming.LowLevelAPI.html) on the terminal or in your Python code. Powered by a Rust core via [PyO3](https://pyo3.rs) for maximum performance.

- 🔥 Works on all platforms (Linux, macOS, Windows)
- 📄 Convert a file from a given file path
- ✏️ Convert a JSON string directly
- ⛓ Read from stdin — pipe in JSON from another command
- 🍰 Extract and convert only a subset of the JSON
- 🤝 Output can be piped or redirected to other commands
- 🧰 Integrate into your workflow with AWS DynamoDB CLI

## Installation

```sh
pip install dynojson
```

## Python API

All functions accept **JSON strings** or **Python dicts/lists** directly. The return type matches the input type.

```python
from dynojson import marshall, unmarshall, get_property

# ── With dicts (recommended) ──────────────────────────────────────

result = marshall({"name": "Alice", "age": 30})
# {"name": {"S": "Alice"}, "age": {"N": "30"}}  ← returns a dict

result = unmarshall({"name": {"S": "Alice"}, "age": {"N": "30"}})
# {"name": "Alice", "age": 30}  ← returns a dict

# ── With strings (also supported) ─────────────────────────────────

result = marshall('{"name": "Alice", "age": 30}')
# '{"name":{"S":"Alice"},"age":{"N":"30"}}'  ← returns a string

result = unmarshall('{"name":{"S":"Alice"},"age":{"N":"30"}}')
# '{"name":"Alice","age":30}'  ← returns a string

# ── Extract a property ────────────────────────────────────────────

subset = get_property({"Items": [{"type": {"S": "fruit"}}]}, "Items")
result = unmarshall(subset)
# [{"type": "fruit"}]
```

## File & Directory API

Process files and directories directly — Rust handles all I/O, skipping Python-Rust FFI overhead for large payloads.

```python
from dynojson import marshall_file, unmarshall_file, marshall_dir, unmarshall_dir

# ── Single file ─────────────────────────────────────────────────

# File → dict (no output_path)
result = marshall_file("data.json")

# File → file (with output_path)
marshall_file("data.json", "output.json")

# With property extraction
result = unmarshall_file("scan.json", get="Items")

# ── Directory batch processing ──────────────────────────────────

# Mirror mode — one output file per input file
count = marshall_dir("input/", "output/")

# Merge mode — all results into a single JSON array
count = unmarshall_dir("input/", "merged.json", merge=True)

# With property extraction (e.g. DynamoDB scan exports)
count = unmarshall_dir("scans/", "output/", get="Items")
```

## CLI Usage

```sh
dynojson <command> [options] <json>

Commands:
  dynojson unmarshall, u    Convert DynamoDB JSON to regular JSON
  dynojson marshall, m      Convert regular JSON to DynamoDB JSON

Options:
  -g <path>                 Extract a property before converting (dot-separated, supports *)
  --version                 Show version
  --help                    Show help
```

### Unmarshall (DynamoDB JSON → regular JSON)

```sh
# From a JSON string
$ dynojson u '{"name":{"S":"Alice"},"age":{"N":"30"}}'
{"name":"Alice","age":30}

# From a file
$ dynojson u data.json

# From stdin
$ cat data.json | dynojson u -

# From AWS CLI
$ aws dynamodb get-item --table-name users --key '{"id":{"S":"1"}}' | dynojson u -g "Item" -
```

### Marshall (regular JSON → DynamoDB JSON)

```sh
# From a JSON string
$ dynojson m '{"name":"Alice","age":30}'
{"name":{"S":"Alice"},"age":{"N":"30"}}

# From a file
$ dynojson m data.json

# From stdin
$ echo '{"name":"Alice"}' | dynojson m -
```

### Extract a subset of JSON with `-g`

Use dot-notation to select a property. Supports numeric array indices and `*` to expand all array items.

```sh
# Get a specific property
$ dynojson m -g "fruits.0.benefits" food.json

# Expand all items
$ dynojson m -g "fruits.*.name" food.json

# With AWS CLI scan output
$ aws dynamodb scan --table-name food | dynojson u -g "Items" -
```

## Parquet Output

Convert JSON or DynamoDB JSON directly to Apache Parquet — ideal for analytics pipelines. Available as a Rust feature (`parquet`) and included in the Python package by default.

### Rust

```toml
dynojson = { version = "0.3", features = ["parquet"] }
```

```rust
use dynojson::parquet::{write_parquet, ParquetOptions};
use serde_json::json;
use std::path::Path;

let records = vec![
    json!({"name": "Alice", "age": 30}),
    json!({"name": "Bob", "age": 25}),
];
write_parquet(&records, Path::new("output.parquet"), &ParquetOptions::default()).unwrap();
```

### Python

```python
from dynojson import to_parquet, unmarshall_to_parquet, unmarshall_dir_to_parquet

# JSON array → Parquet
to_parquet([{"name": "Alice", "age": 30}], "output.parquet")

# DynamoDB JSON file → Parquet (unmarshall + convert)
unmarshall_to_parquet("scan_result.json", "output.parquet", get="Items")

# Directory of DynamoDB JSON files → single Parquet
count = unmarshall_dir_to_parquet("exports/", "merged.parquet")
```

### Options

All Parquet functions accept these keyword arguments:

| Option | Default | Description |
|--------|---------|-------------|
| `compression` | `"snappy"` | `"snappy"`, `"gzip"`, `"zstd"`, `"lz4"`, `"none"` |
| `batch_size` | `8192` | Rows per internal RecordBatch |
| `columns` | `None` | List of column names to include (projection) |
| `column_specs` | `None` | List of `"name:type"` specs with optional type overrides |
| `flatten` | `False` | Flatten nested JSON maps into dot-separated columns |
| `flatten_depth` | `None` | Max nesting depth to flatten (`None` = unlimited) |
| `flatten_separator` | `"."` | Separator for flattened keys |
| `flatten_arrays` | `False` | Also flatten arrays with index suffixes |

### Column Type Specification

Use `column_specs` to select columns and optionally override their Arrow types:

```python
to_parquet(data, "output.parquet", column_specs=["id:int64", "name:string", "tags:list<string>"])
```

Supported types: `string`/`utf8`, `int32`, `int64`, `float32`/`float`, `float64`/`double`, `bool`/`boolean`, `binary`, `list<T>`.

### Flatten Nested Maps

```python
# {"profile": {"bio": "Engineer"}} → columns: profile.bio
to_parquet(data, "output.parquet", flatten=True)

# Control depth (only top level)
to_parquet(data, "output.parquet", flatten=True, flatten_depth=1)

# Custom separator
to_parquet(data, "output.parquet", flatten=True, flatten_separator="__")
```

## DynamoDB type mapping

| JSON type | DynamoDB descriptor |
|-----------|---------------------|
| String    | `{"S": "…"}`       |
| Number    | `{"N": "…"}`       |
| Boolean   | `{"BOOL": …}`     |
| Null      | `{"NULL": true}`   |
| Array     | `{"L": […]}`      |
| Object    | `{"M": {…}}`      |

String sets (`SS`), number sets (`NS`), and binary types (`B`, `BS`) are also supported during unmarshalling.

## Benchmarks

The dict path is faster than the string path because it skips two JSON serialization round-trips (`json.dumps` + `json.loads` on the Python side).

| Payload | Marshall speedup | Unmarshall speedup |
|---------|------------------|--------------------|
| Small (1 item) | 1.28x | 1.15x |
| Medium (100 items) | 1.20x | 1.22x |
| Large (10,000 items) | 1.14x | 1.22x |

Run the benchmark yourself:

```sh
maturin develop --release
python benchmarks/bench_marshall.py
```

## Development

### Prerequisites

- [Rust](https://rustup.rs/) (stable)
- Python 3.10+
- [uv](https://docs.astral.sh/uv/) (recommended) or pip
- [maturin](https://www.maturin.rs/)

### API Documentation

Generate and view the Rust documentation locally:

```sh
cargo doc --features parquet --open
```

All public types and functions are documented with `///` doc comments and examples.

### Setup

```sh
# Clone the repo
git clone https://github.com/cykruss/dynojson.git
cd dynojson

# Create a virtual environment
uv venv
source .venv/bin/activate

# Install build and test dependencies
uv pip install maturin pytest

# Build and install in development mode
maturin develop

# Run Rust tests
cargo test --lib
cargo test --lib --features parquet

# Run Python tests
pytest tests/ -v

# Run Parquet benchmarks
cargo bench --features parquet
```

### Project structure

```
dynojson/
├── Cargo.toml              # Rust package manifest
├── pyproject.toml           # Python package manifest (maturin build)
├── README.md
├── LICENSE
├── CONTRIBUTING.md
├── src/
│   ├── lib.rs               # PyO3 module + re-exports
│   ├── error.rs             # Custom error types (thiserror)
│   ├── marshall.rs          # Regular JSON → DynamoDB JSON
│   ├── unmarshall.rs        # DynamoDB JSON → regular JSON
│   ├── property.rs          # Dot-path property extraction
│   └── parquet.rs           # Parquet output (feature-gated)
├── python/
│   └── dynojson/
│       ├── __init__.py      # Public Python API
│       ├── _dynojson.pyi    # Type stubs
│       └── cli.py           # CLI entry point
├── benches/
│   └── parquet_bench.rs    # Criterion benchmarks for Parquet output
├── benchmarks/
│   └── bench_marshall.py   # String vs dict path benchmark
└── tests/
    ├── test_marshall.py
    ├── test_unmarshall.py
    ├── test_property.py
    ├── test_file_io.py
    └── test_cli.py
```

## Acknowledgements

This project was inspired by [ddbjson](https://github.com/duartealexf/ddbjson) by [Alexandre Duarte](https://github.com/duartealexf), an excellent Node.js CLI tool for converting DynamoDB JSON. `dynojson` is a ground-up Rust rewrite with Python bindings, building on the same ideas.

## License

[MIT](LICENSE)
