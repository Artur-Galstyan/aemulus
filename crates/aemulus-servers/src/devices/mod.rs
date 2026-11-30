use std::time::Duration;

use aemulus_proto::sim::v1::{
    GetJointRequest, GetTimeRequest, SetActuatorRequest, sim_service_client::SimServiceClient,
};
use tonic::{Status, transport::Channel};

pub mod hotel;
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

pub const TICK: Duration = Duration::from_millis(100);

pub async fn sim_time(sim: &mut SimServiceClient<Channel>) -> Result<f64, tonic::Status> {
    Ok(sim.get_time(GetTimeRequest {}).await?.into_inner().time)
}

async fn position(sim: &SimServiceClient<Channel>, joint: &str) -> Result<f64, Status> {
    let response = sim
        .clone()
        .get_joint(GetJointRequest {
            joint: joint.to_string(),
        })
        .await?;
    Ok(response.into_inner().position)
}

pub(crate) async fn move_and_wait(
    sim: &SimServiceClient<Channel>,
    joint: &str,
    target: f64,
    timeout: Duration,
) -> Result<(), Status> {
    sim.clone()
        .set_actuator(SetActuatorRequest {
            actuator: joint.to_string(),
            value: target,
        })
        .await?;
    let wait = async {
        loop {
            if (position(sim, joint).await? - target).abs() < 0.001 {
                return Ok(());
            }
            tokio::time::sleep(TICK).await;
        }
    };
    tokio::time::timeout(timeout, wait)
        .await
        .map_err(|_| Status::deadline_exceeded(format!("the {joint} did not reach its position")))?
}
