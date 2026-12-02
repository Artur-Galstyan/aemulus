use aemulus_servers::models::ModelIdentifier;
use clap::ValueEnum;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

#[pyfunction]
fn start_sim_server(
    device_name: String,
    model: String,
    sim_url: String,
    server_url: String,
    port: u16,
) -> PyResult<()> {
    let _ = tracing_subscriber::fmt::try_init();
    let model = ModelIdentifier::from_str(&model, false).map_err(PyValueError::new_err)?;
    if let Err(e) = aemulus_servers::start_sim_server(device_name, model, sim_url, server_url, port)
    {
        return Err(PyValueError::new_err(e));
    }

    Ok(())
}

#[pymodule]
#[pyo3(name = "_native")]
fn native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(start_sim_server, m)?)?;
    Ok(())
}
