use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use dynojson::parquet::{write_parquet_bytes, FlattenOptions, ParquetOptions};
use serde_json::{json, Value};

/// Generate N flat JSON records.
fn flat_records(n: usize) -> Vec<Value> {
    (0..n)
        .map(|i| {
            json!({
                "id": i,
                "name": format!("user_{i}"),
                "email": format!("user_{i}@example.com"),
                "age": 20 + (i % 50),
                "active": i % 2 == 0,
                "score": i as f64 * 1.5
            })
        })
        .collect()
}

/// Generate N nested JSON records (simulating DynamoDB-style data).
fn nested_records(n: usize) -> Vec<Value> {
    (0..n)
        .map(|i| {
            json!({
                "id": i,
                "profile": {
                    "name": format!("user_{i}"),
                    "address": {
                        "city": "Springfield",
                        "zip": format!("{:05}", i % 100000)
                    }
                },
                "tags": ["admin", "user"],
                "metadata": {
                    "created": "2024-01-01",
                    "version": i % 10
                }
            })
        })
        .collect()
}

fn bench_write_parquet(c: &mut Criterion) {
    let mut group = c.benchmark_group("write_parquet");

    for size in [100, 1_000, 10_000] {
        let records = flat_records(size);
        group.bench_with_input(BenchmarkId::new("flat", size), &records, |b, records| {
            b.iter(|| {
                write_parquet_bytes(records, &ParquetOptions::default()).unwrap();
            });
        });
    }

    for size in [100, 1_000, 10_000] {
        let records = nested_records(size);
        group.bench_with_input(BenchmarkId::new("nested", size), &records, |b, records| {
            b.iter(|| {
                write_parquet_bytes(records, &ParquetOptions::default()).unwrap();
            });
        });
    }

    group.finish();
}

fn bench_flatten(c: &mut Criterion) {
    let mut group = c.benchmark_group("flatten");
    let opts = FlattenOptions::default();

    for size in [100, 1_000, 10_000] {
        let records = nested_records(size);
        group.bench_with_input(
            BenchmarkId::new("default_opts", size),
            &records,
            |b, records| {
                b.iter(|| {
                    let _: Vec<Value> = records
                        .iter()
                        .map(|r| dynojson::parquet::flatten_json(r, &opts))
                        .collect();
                });
            },
        );
    }

    group.finish();
}

fn bench_flatten_then_parquet(c: &mut Criterion) {
    let mut group = c.benchmark_group("flatten_then_parquet");
    let opts = ParquetOptions {
        flatten: Some(FlattenOptions::default()),
        ..Default::default()
    };

    for size in [100, 1_000, 10_000] {
        let records = nested_records(size);
        group.bench_with_input(BenchmarkId::new("nested", size), &records, |b, records| {
            b.iter(|| {
                write_parquet_bytes(records, &opts).unwrap();
            });
        });
    }

    group.finish();
}

fn bench_column_projection(c: &mut Criterion) {
    let mut group = c.benchmark_group("column_projection");
    let records = flat_records(10_000);

    let opts_all = ParquetOptions::default();
    group.bench_function("all_columns", |b| {
        b.iter(|| {
            write_parquet_bytes(&records, &opts_all).unwrap();
        });
    });

    let opts_proj = ParquetOptions {
        columns: Some(vec!["id".into(), "name".into()]),
        ..Default::default()
    };
    group.bench_function("2_of_6_columns", |b| {
        b.iter(|| {
            write_parquet_bytes(&records, &opts_proj).unwrap();
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_write_parquet,
    bench_flatten,
    bench_flatten_then_parquet,
    bench_column_projection,
);
criterion_main!(benches);
