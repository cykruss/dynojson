"""
dynojson — Marshall/unmarshall JSON to/from DynamoDB JSON format.

Powered by a Rust core via PyO3 for maximum performance.

Functions
---------
marshall(json_str) -> str
    Convert a regular JSON string to DynamoDB JSON format.

unmarshall(json_str) -> str
    Convert a DynamoDB JSON string to regular JSON format.

get_property(json_str, path) -> str
    Extract a nested property from a JSON string by dot-separated path.
    Supports ``*`` wildcard to expand array items.
"""

from ._dynojson import (
    __version__,
    get_property,
    marshall,
    marshall_dir,
    marshall_file,
    unmarshall,
    unmarshall_dir,
    unmarshall_file,
)

__all__ = [
    "marshall",
    "unmarshall",
    "marshall_file",
    "unmarshall_file",
    "marshall_dir",
    "unmarshall_dir",
    "get_property",
    "__version__",
]

# Parquet support is optional — only available when compiled with the "parquet" feature.
try:
    from ._dynojson import to_parquet, unmarshall_dir_to_parquet, unmarshall_to_parquet

    __all__ += ["to_parquet", "unmarshall_to_parquet", "unmarshall_dir_to_parquet"]
except ImportError:
    pass
