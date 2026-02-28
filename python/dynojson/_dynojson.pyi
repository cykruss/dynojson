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

__version__: str
