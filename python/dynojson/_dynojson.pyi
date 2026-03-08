"""Type stubs for the dynojson._dynojson native extension module."""

from typing import Any, overload

@overload
def marshall(input: str) -> str: ...
@overload
def marshall(input: dict[str, Any] | list[Any]) -> dict[str, Any] | list[Any]: ...
def marshall(input: str | dict[str, Any] | list[Any]) -> str | dict[str, Any] | list[Any]:
    """Convert regular JSON to DynamoDB JSON format.

    Accepts a JSON string, dict, or list. Returns the same type as the input.

    Args:
        input: A valid JSON string, dict, or list.

    Returns:
        DynamoDB JSON in the same type as the input (str, dict, or list).

    Raises:
        ValueError: If the input is not valid JSON.
    """
    ...

@overload
def unmarshall(input: str) -> str: ...
@overload
def unmarshall(input: dict[str, Any] | list[Any]) -> dict[str, Any] | list[Any]: ...
def unmarshall(input: str | dict[str, Any] | list[Any]) -> str | dict[str, Any] | list[Any]:
    """Convert DynamoDB JSON to regular JSON format.

    Accepts a JSON string, dict, or list. Returns the same type as the input.

    Args:
        input: A valid DynamoDB JSON string, dict, or list.

    Returns:
        Regular JSON in the same type as the input (str, dict, or list).

    Raises:
        ValueError: If the input is not valid JSON or contains unknown
            DynamoDB type descriptors.
    """
    ...

@overload
def get_property(input: str, path: str) -> str: ...
@overload
def get_property(input: dict[str, Any] | list[Any], path: str) -> Any: ...
def get_property(input: str | dict[str, Any] | list[Any], path: str) -> str | Any:
    """Extract a nested property from JSON by dot-separated path.

    Supports numeric array indices (e.g. ``"items.0.name"``) and a single
    ``*`` wildcard to expand all array elements (e.g. ``"items.*.name"``).

    Accepts a JSON string, dict, or list. Returns the same type as the input.

    Args:
        input: A valid JSON string, dict, or list.
        path: Dot-separated property path.

    Returns:
        The extracted property, in the same type as the input.

    Raises:
        ValueError: If the path is invalid, the property is not found, or
            the property resolves to a non-object value.
    """
    ...

@overload
def marshall_file(
    input_path: str, output_path: str, *, get: str | None = None
) -> None: ...
@overload
def marshall_file(
    input_path: str, *, get: str | None = None
) -> dict[str, Any] | list[Any]: ...
def marshall_file(
    input_path: str, output_path: str | None = None, *, get: str | None = None
) -> dict[str, Any] | list[Any] | None:
    """Read a JSON file, marshall to DynamoDB JSON format.

    When ``output_path`` is given, writes the result to that file and returns
    ``None``.  Otherwise returns the result as a Python dict or list.

    Args:
        input_path: Path to a JSON file.
        output_path: Optional path to write the result to.
        get: Optional dot-separated property path to extract before marshalling.

    Raises:
        ValueError: If the file cannot be read, contains invalid JSON, or the
            property path is invalid.
    """
    ...

@overload
def unmarshall_file(
    input_path: str, output_path: str, *, get: str | None = None
) -> None: ...
@overload
def unmarshall_file(
    input_path: str, *, get: str | None = None
) -> dict[str, Any] | list[Any]: ...
def unmarshall_file(
    input_path: str, output_path: str | None = None, *, get: str | None = None
) -> dict[str, Any] | list[Any] | None:
    """Read a DynamoDB JSON file, unmarshall to regular JSON.

    When ``output_path`` is given, writes the result to that file and returns
    ``None``.  Otherwise returns the result as a Python dict or list.

    Args:
        input_path: Path to a DynamoDB JSON file.
        output_path: Optional path to write the result to.
        get: Optional dot-separated property path to extract before unmarshalling.

    Raises:
        ValueError: If the file cannot be read, contains invalid JSON, contains
            unknown DynamoDB type descriptors, or the property path is invalid.
    """
    ...

def marshall_dir(
    input_dir: str,
    output_path: str,
    *,
    get: str | None = None,
    merge: bool = False,
) -> int:
    """Process all ``.json`` files in a directory, marshalling each to DynamoDB JSON.

    In mirror mode (default), writes each result to ``output_path/<filename>``.
    In merge mode (``merge=True``), writes all results as a single JSON array
    to ``output_path``.

    Args:
        input_dir: Path to a directory containing JSON files.
        output_path: Output directory (mirror mode) or output file (merge mode).
        get: Optional dot-separated property path to extract from each file
            before marshalling.
        merge: If ``True``, merge all results into a single JSON array file.

    Returns:
        The number of ``.json`` files processed.

    Raises:
        ValueError: If the directory cannot be read, a file contains invalid
            JSON, or the property path is invalid.
    """
    ...

def unmarshall_dir(
    input_dir: str,
    output_path: str,
    *,
    get: str | None = None,
    merge: bool = False,
) -> int:
    """Process all ``.json`` files in a directory, unmarshalling each from DynamoDB JSON.

    In mirror mode (default), writes each result to ``output_path/<filename>``.
    In merge mode (``merge=True``), writes all results as a single JSON array
    to ``output_path``.

    Args:
        input_dir: Path to a directory containing DynamoDB JSON files.
        output_path: Output directory (mirror mode) or output file (merge mode).
        get: Optional dot-separated property path to extract from each file
            before unmarshalling.
        merge: If ``True``, merge all results into a single JSON array file.

    Returns:
        The number of ``.json`` files processed.

    Raises:
        ValueError: If the directory cannot be read, a file contains invalid
            JSON, contains unknown DynamoDB type descriptors, or the property
            path is invalid.
    """
    ...

def to_parquet(
    input: str | list[dict[str, Any]],
    output_path: str,
    *,
    compression: str = "snappy",
    batch_size: int = 8192,
    columns: list[str] | None = None,
    column_specs: list[str] | None = None,
    flatten: bool = False,
    flatten_depth: int | None = None,
    flatten_separator: str = ".",
    flatten_arrays: bool = False,
) -> None:
    """Convert a JSON array to a Parquet file.

    Args:
        input: A JSON string (array) or list of dicts.
        output_path: Path to write the ``.parquet`` file.
        compression: Compression codec — ``"snappy"`` (default), ``"gzip"``,
            ``"zstd"``, ``"lz4"``, or ``"none"``.
        batch_size: Maximum rows per internal RecordBatch (default: 8192).
        columns: Optional list of column names to include (projection).
        column_specs: Optional list of ``"name:type"`` specs for column
            selection with type overrides. Supersedes ``columns``.
        flatten: If ``True``, flatten nested JSON maps into dot-separated
            column names before writing.
        flatten_depth: Maximum nesting depth to flatten (default: unlimited).
        flatten_separator: Separator for flattened keys (default: ``"."``).
        flatten_arrays: If ``True``, also flatten arrays with index suffixes.

    Raises:
        ValueError: If the input is not a valid JSON array, or a Parquet/Arrow
            error occurs during conversion.
    """
    ...

def unmarshall_to_parquet(
    input_path: str,
    output_path: str,
    *,
    get: str | None = None,
    compression: str = "snappy",
    batch_size: int = 8192,
    columns: list[str] | None = None,
    column_specs: list[str] | None = None,
    flatten: bool = False,
    flatten_depth: int | None = None,
    flatten_separator: str = ".",
    flatten_arrays: bool = False,
) -> None:
    """Unmarshall a DynamoDB JSON file and write the result as Parquet.

    Args:
        input_path: Path to a DynamoDB JSON file.
        output_path: Path to write the ``.parquet`` file.
        get: Optional dot-separated property path to extract before
            unmarshalling.
        compression: Compression codec (default: ``"snappy"``).
        batch_size: Maximum rows per internal RecordBatch (default: 8192).
        columns: Optional column projection list.
        column_specs: Optional ``"name:type"`` specs (supersedes ``columns``).
        flatten: Flatten nested maps (default: ``False``).
        flatten_depth: Max flatten depth (default: unlimited).
        flatten_separator: Separator for flattened keys (default: ``"."``).
        flatten_arrays: Also flatten arrays (default: ``False``).

    Raises:
        ValueError: If the file cannot be read, the unmarshalled result is not
            an array, or a Parquet/Arrow error occurs.
    """
    ...

def unmarshall_dir_to_parquet(
    input_dir: str,
    output_path: str,
    *,
    get: str | None = None,
    compression: str = "snappy",
    batch_size: int = 8192,
    columns: list[str] | None = None,
    column_specs: list[str] | None = None,
    flatten: bool = False,
    flatten_depth: int | None = None,
    flatten_separator: str = ".",
    flatten_arrays: bool = False,
) -> int:
    """Unmarshall all DynamoDB JSON files in a directory into a single Parquet file.

    Processes all ``.json`` files in ``input_dir``, unmarshalls each from
    DynamoDB JSON, and merges the results into a single Parquet file at
    ``output_path``.

    Args:
        input_dir: Path to a directory containing DynamoDB JSON files.
        output_path: Path to write the merged ``.parquet`` file.
        get: Optional property path to extract from each file.
        compression: Compression codec (default: ``"snappy"``).
        batch_size: Maximum rows per internal RecordBatch (default: 8192).
        columns: Optional column projection list.
        column_specs: Optional ``"name:type"`` specs (supersedes ``columns``).
        flatten: Flatten nested maps (default: ``False``).
        flatten_depth: Max flatten depth (default: unlimited).
        flatten_separator: Separator for flattened keys (default: ``"."``).
        flatten_arrays: Also flatten arrays (default: ``False``).

    Returns:
        The number of ``.json`` files processed.

    Raises:
        ValueError: If the directory cannot be read, a file contains invalid
            JSON, or a Parquet/Arrow error occurs.
    """
    ...

__version__: str
