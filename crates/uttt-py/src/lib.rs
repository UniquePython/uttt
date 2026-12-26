use pyo3::prelude::*;

#[pymodule]
#[pyo3(name = "_core")]
mod _core {
    use pyo3::prelude::*;

    #[pyfunction]
    fn ping() -> &'static str {
        "pong"
    }
}
