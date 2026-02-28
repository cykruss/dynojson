//! # dynojson
//!
//! **Marshall / unmarshall JSON to and from DynamoDB JSON format.**
//!
//! This crate provides a fast, pure-Rust implementation of the DynamoDB JSON
//! conversion routines (equivalent to the AWS SDK `@aws-sdk/util-dynamodb`
//! `marshall` / `unmarshall` helpers) plus a JSON property-path extractor
//! with dot-notation and wildcard support.
//!
//! It can be used as a **Rust library** (`cargo add dynojson`) or as a
//! **Python package** (`pip install dynojson`) — the Python extension is
//! compiled via [PyO3](https://pyo3.rs) when the `python` feature is enabled.
//!
//! ## Rust usage
//!
//! ```rust
//! use dynojson::marshall::marshall_top_level;
//! use dynojson::unmarshall::unmarshall_top_level;
//!
//! let regular = serde_json::json!({"name": "Alice", "age": 30});
//! let ddb = marshall_top_level(&regular);
//! let back = unmarshall_top_level(&ddb).unwrap();
//! assert_eq!(regular, back);
//! ```
//!
//! ## Modules
//!
//! - [`marshall`] — regular JSON → DynamoDB JSON
//! - [`unmarshall`] — DynamoDB JSON → regular JSON
//! - [`property`] — dot-path property extraction with `*` wildcard
//! - [`error`] — error types

pub mod error;
pub mod marshall;
pub mod property;
pub mod unmarshall;

// ── Python bindings (only compiled with the "python" feature) ──────────────

#[cfg(feature = "python")]
mod python {
    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;
    use pyo3::types::PyString;

    use crate::error::DynoError;
    use crate::{marshall, property, unmarshall};

    /// Package version, injected at compile time from Cargo.toml.
    const VERSION: &str = env!("CARGO_PKG_VERSION");

    /// Convert a [`DynoError`] into a Python `ValueError`.
    fn dyno_err(err: DynoError) -> PyErr {
        PyValueError::new_err(err.to_string())
    }

    /// Convert a [`serde_json::Error`] into a Python `ValueError`.
    fn json_err(err: serde_json::Error) -> PyErr {
        PyValueError::new_err(err.to_string())
    }

    /// Parse a `PyAny` input into a `serde_json::Value`.
    ///
    /// Returns `(value, was_str)` — the boolean tracks whether the input was a
    /// string so we can return the same type.
    fn parse_input(input: &Bound<'_, PyAny>) -> PyResult<(serde_json::Value, bool)> {
        if let Ok(s) = input.downcast::<PyString>() {
            let json_str = s.to_str()?;
            let value = serde_json::from_str(json_str).map_err(json_err)?;
            Ok((value, true))
        } else {
            let value: serde_json::Value =
                pythonize::depythonize(input).map_err(|e| PyValueError::new_err(e.to_string()))?;
            Ok((value, false))
        }
    }

    /// Convert a `serde_json::Value` back to Python, matching the input type.
    ///
    /// If the caller passed a string, return a JSON string. If they passed a
    /// dict/list, return a native Python object.
    fn to_output(py: Python<'_>, value: &serde_json::Value, as_str: bool) -> PyResult<PyObject> {
        if as_str {
            let s = serde_json::to_string(value).map_err(json_err)?;
            Ok(s.into_pyobject(py)?.into_any().unbind())
        } else {
            pythonize::pythonize(py, value)
                .map(|bound| bound.unbind())
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
    }

    /// Convert regular JSON to DynamoDB JSON format.
    ///
    /// Accepts a JSON string, dict, or list. Returns the same type as the input.
    #[pyfunction]
    #[pyo3(name = "marshall")]
    fn py_marshall(input: &Bound<'_, PyAny>) -> PyResult<PyObject> {
        let (value, as_str) = parse_input(input)?;
        let converted = marshall::marshall_top_level(&value);
        Python::with_gil(|py| to_output(py, &converted, as_str))
    }

    /// Convert DynamoDB JSON to regular JSON format.
    ///
    /// Accepts a JSON string, dict, or list. Returns the same type as the input.
    #[pyfunction]
    #[pyo3(name = "unmarshall")]
    fn py_unmarshall(input: &Bound<'_, PyAny>) -> PyResult<PyObject> {
        let (value, as_str) = parse_input(input)?;
        let converted = unmarshall::unmarshall_top_level(&value).map_err(dyno_err)?;
        Python::with_gil(|py| to_output(py, &converted, as_str))
    }

    /// Extract a nested property from JSON by dot-separated path.
    ///
    /// Accepts a JSON string, dict, or list. Returns the same type as the input.
    #[pyfunction]
    #[pyo3(name = "get_property")]
    fn py_get_property(input: &Bound<'_, PyAny>, path: &str) -> PyResult<PyObject> {
        let (value, as_str) = parse_input(input)?;
        let result = property::get_property(&value, path).map_err(dyno_err)?;

        match result {
            Some(v) => Python::with_gil(|py| to_output(py, &v, as_str)),
            None => Err(dyno_err(DynoError::PropertyNotFound {
                path: path.to_owned(),
            })),
        }
    }

    /// The native extension module exposed to Python as `dynojson._dynojson`.
    #[pymodule]
    #[pyo3(name = "_dynojson")]
    pub fn init(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add("__version__", VERSION)?;
        m.add_function(wrap_pyfunction!(py_marshall, m)?)?;
        m.add_function(wrap_pyfunction!(py_unmarshall, m)?)?;
        m.add_function(wrap_pyfunction!(py_get_property, m)?)?;
        Ok(())
    }
}
