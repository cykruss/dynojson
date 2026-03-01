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

__version__: str
