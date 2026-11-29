pub mod pf400;
pub mod reader;
pub mod shaker;
pub mod starlet;

pub(crate) fn check(name: &str, value: f64, (min, max): (f64, f64)) -> Result<(), tonic::Status> {
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(tonic::Status::invalid_argument(format!(
            "{name} {value} is outside {min} to {max}"
        )))
    }
}
