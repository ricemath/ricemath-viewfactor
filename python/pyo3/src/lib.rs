//! The pyo3 module `pyrmathviewfactor._native_pyo3`.
//!
//! The exception classes have the names, bases and fields of `python/pyrmathviewfactor/_errors.py`.
//! A core error gets the status that the C interface gives for it (`error_code` of the C crate),
//! so it raises the class that the ctypes layer raises for the same C status, with the same text.

use pyo3::create_exception;
use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_viewfactor::Error;

mod api;
mod keep;
use api::add_functions;
use ricemath_viewfactor_capi::{
    RM_VIEWFACTOR_INVALID_INPUT, RM_VIEWFACTOR_NO_VALUE, RM_VIEWFACTOR_NULL_POINTER,
    RM_VIEWFACTOR_PANIC, RM_VIEWFACTOR_UNKNOWN_ERROR, error_code,
};

create_exception!(
    pyrmathviewfactor._native_pyo3,
    ViewfactorError,
    PyException,
    "A failure with the original status, field, reason and numeric detail."
);

/// The kind names, in the order of the C status numbers (as in `_errors.py`).
const KINDS: &str = "OK INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR";

/// The fields of the C detail that are set only when their bit is set (never by a core error).
const OPTIONAL_FIELDS: [&str; 5] = [
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
];

/// The status number, class name and second base of each subclass of `ViewfactorError`.
fn subclasses(py: Python<'_>) -> [(i32, &'static str, Bound<'_, PyType>); 5] {
    [
        (
            RM_VIEWFACTOR_INVALID_INPUT,
            "InvalidInputError",
            py.get_type::<PyValueError>(),
        ),
        (
            RM_VIEWFACTOR_NO_VALUE,
            "NoValueError",
            py.get_type::<PyArithmeticError>(),
        ),
        (
            RM_VIEWFACTOR_NULL_POINTER,
            "NullPointerError",
            py.get_type::<PyValueError>(),
        ),
        (
            RM_VIEWFACTOR_PANIC,
            "PanicError",
            py.get_type::<PyArithmeticError>(),
        ),
        (
            RM_VIEWFACTOR_UNKNOWN_ERROR,
            "UnknownError",
            py.get_type::<PyException>(),
        ),
    ]
}

/// The name that `rm_viewfactor_error_kind_name` returns for the low byte of a status.
fn kind_name(status: i32) -> &'static str {
    match status & 255 {
        0 => "ok",
        1 => "invalid_input",
        2 => "no_value",
        3 => "null_pointer",
        4 => "panic",
        5 => "unknown_error",
        _ => "unknown",
    }
}

/// Make the exception for a core error, as the ctypes layer makes it for the same C status.
fn raise(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    build(py, e, inputs).unwrap_or_else(|err| err)
}

fn build(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyResult<PyErr> {
    let status = error_code(e, inputs);
    // The same field and reason as `fault_of` of the C crate.
    let (name, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    let errors = py
        .import("pyrmathviewfactor._native_pyo3")?
        .getattr("ERRORS")?;
    let class = match errors.get_item(status & 255) {
        Ok(class) => class,
        Err(_) => errors.get_item(RM_VIEWFACTOR_UNKNOWN_ERROR)?,
    };
    let kind_name = kind_name(status);
    let error = class.call1((format!("{kind_name}: {name}: {reason}"),))?;
    error.setattr("status", status)?;
    error.setattr("kind", status & 255)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", name)?;
    error.setattr("reason", reason)?;
    let position = status >> 8;
    error.setattr("position", (position != 0).then(|| position - 1))?;
    for field in OPTIONAL_FIELDS {
        error.setattr(field, py.None())?;
    }
    Ok(PyErr::from_value(error))
}

/// Reverse view factor by reciprocity; a probe of the error map (the API comes in a later part).
#[pyfunction]
#[pyo3(name = "_reciprocity")]
fn reciprocity_probe(py: Python<'_>, f12: f64, a1: f64, a2: f64) -> PyResult<f64> {
    ricemath_viewfactor::relations::reciprocity(f12, a1, a2)
        .map_err(|e| raise(py, &e, &["f12", "a1", "a2"]))
}

/// The module `pyrmathviewfactor._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let base = py.get_type::<ViewfactorError>();
    m.add("ViewfactorError", &base)?;
    m.add("KINDS", KINDS)?;
    m.add("__version__", ricemath_viewfactor::VERSION)?;
    let errors = PyDict::new(py);
    let type_ = py.import("builtins")?.getattr("type")?;
    for (status, name, second) in subclasses(py) {
        let bases = PyTuple::new(py, [base.as_any(), second.as_any()])?;
        let class = type_.call1((name, bases, PyDict::new(py)))?;
        class.setattr("__module__", "pyrmathviewfactor._native_pyo3")?;
        m.add(name, &class)?;
        errors.set_item(status, class)?;
    }
    m.add("ERRORS", errors)?;
    m.add_function(wrap_pyfunction!(reciprocity_probe, m)?)?;
    add_functions(m)?;
    Ok(())
}
