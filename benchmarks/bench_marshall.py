"""Benchmark: dict path vs string path for marshall/unmarshall.

Compares the two ways to use dynojson:

  String path:  json.dumps(data) → marshall(str) → json.loads(result)
  Dict path:    marshall(dict) → result is already a dict

Usage:
    python benchmarks/bench_marshall.py
"""

import json
import timeit

from dynojson import marshall, unmarshall


def make_item(i: int) -> dict:
    """Generate a realistic DynamoDB-style item."""
    return {
        "id": f"user-{i}",
        "name": f"User {i}",
        "age": 20 + (i % 50),
        "active": i % 2 == 0,
        "tags": ["admin", "dev"] if i % 3 == 0 else ["viewer"],
        "scores": [i * 10, i * 20, i * 30],
        "profile": {
            "bio": f"Bio for user {i}",
            "level": i % 10,
        },
    }


PAYLOADS = {
    "small (1 item)": make_item(0),
    "medium (100 items)": [make_item(i) for i in range(100)],
    "large (10,000 items)": [make_item(i) for i in range(10_000)],
}

ITERATIONS = {
    "small (1 item)": 10_000,
    "medium (100 items)": 1_000,
    "large (10,000 items)": 50,
}


def bench_marshall_string(data):
    """String path: json.dumps → marshall(str) → json.loads."""
    s = json.dumps(data)
    result = marshall(s)
    json.loads(result)


def bench_marshall_dict(data):
    """Dict path: marshall(dict) directly."""
    marshall(data)


def bench_unmarshall_string(data):
    """String path: json.dumps → unmarshall(str) → json.loads."""
    s = json.dumps(data)
    result = unmarshall(s)
    json.loads(result)


def bench_unmarshall_dict(data):
    """Dict path: unmarshall(dict) directly."""
    unmarshall(data)


def run():
    print("=" * 70)
    print("dynojson benchmark: dict path vs string path")
    print("=" * 70)

    for label, data in PAYLOADS.items():
        n = ITERATIONS[label]

        # Pre-marshall for unmarshall benchmarks
        marshalled_dict = marshall(data)
        marshalled_str = json.dumps(marshalled_dict)

        print(f"\n--- {label} ({n} iterations) ---")

        # Marshall benchmarks
        t_str = timeit.timeit(lambda: bench_marshall_string(data), number=n)
        t_dict = timeit.timeit(lambda: bench_marshall_dict(data), number=n)
        speedup = t_str / t_dict if t_dict > 0 else float("inf")

        print(f"  marshall (string path): {t_str:.4f}s")
        print(f"  marshall (dict path):   {t_dict:.4f}s")
        print(f"  speedup:                {speedup:.2f}x")

        # Unmarshall benchmarks
        t_str = timeit.timeit(
            lambda: bench_unmarshall_string(marshalled_dict), number=n
        )
        t_dict = timeit.timeit(
            lambda: bench_unmarshall_dict(marshalled_dict), number=n
        )
        speedup = t_str / t_dict if t_dict > 0 else float("inf")

        print(f"  unmarshall (string path): {t_str:.4f}s")
        print(f"  unmarshall (dict path):   {t_dict:.4f}s")
        print(f"  speedup:                  {speedup:.2f}x")

    print()


if __name__ == "__main__":
    run()
