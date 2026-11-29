use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use aemulus_proto::{
    sila2::{
        dev::arturgalstyan::readers::platereader::v1::{
            CloseDrawerParameters, CloseDrawerResponses, OpenDrawerParameters, OpenDrawerResponses,
            ReadParameters, ReadResponses, SubscribeDrawerOpenParameters,
            SubscribeDrawerOpenResponses, plate_reader_server::PlateReader,
        },
        org::silastandard::{
            Boolean, CommandConfirmation, CommandExecutionUuid, ExecutionInfo, Real,
            execution_info::CommandStatus,
        },
    },
    sim::v1::{GetJointRequest, SetActuatorRequest, sim_service_client::SimServiceClient},
};
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status, codegen::BoxStream, transport::Channel};
use uuid::Uuid;

use crate::{models::ReaderSpec, sim_time};

const DRAWER_TIMEOUT: Duration = Duration::from_secs(10);
const TICK: Duration = Duration::from_millis(100);

type CommandIdToStatus = HashMap<String, (CommandStatus, f64)>;
type Reads = Arc<Mutex<CommandIdToStatus>>;

pub(crate) struct ReaderSim {
    pub sim: SimServiceClient<Channel>,
    pub device_name: String,
    pub spec: ReaderSpec,
    pub reads: Reads,
}

impl ReaderSim {
    async fn position(&self, joint: &str) -> Result<f64, Status> {
        let joint = format!("{}/{joint}", self.device_name);
        let response = self
            .sim
            .clone()
            .get_joint(GetJointRequest { joint })
            .await?;
        Ok(response.into_inner().position)
    }

    async fn drawer(&self) -> Result<f64, Status> {
        self.position("drawer").await
    }

    /// Moves the joint `joint` with the actuator of the same name and waits until it arrives.
    async fn move_and_wait(&self, joint: &str, target: f64) -> Result<(), Status> {
        let actuator = format!("{}/{joint}", self.device_name);
        self.sim
            .clone()
            .set_actuator(SetActuatorRequest {
                actuator,
                value: target,
            })
            .await?;
        let wait = async {
            loop {
                if (self.position(joint).await? - target).abs() < 0.001 {
                    return Ok(());
                }
                tokio::time::sleep(TICK).await;
            }
        };
        tokio::time::timeout(DRAWER_TIMEOUT, wait)
            .await
            .map_err(|_| {
                Status::deadline_exceeded(format!("the {joint} did not reach its position"))
            })?
    }

    fn reads(&self) -> Result<std::sync::MutexGuard<'_, CommandIdToStatus>, Status> {
        self.reads
            .lock()
            .map_err(|_| Status::internal("reads lock poisoned"))
    }
}

#[tonic::async_trait]
impl PlateReader for ReaderSim {
    type Read_InfoStream = BoxStream<ExecutionInfo>;
    type Subscribe_DrawerOpenStream = BoxStream<SubscribeDrawerOpenResponses>;

    async fn open_drawer(
        &self,
        _: Request<OpenDrawerParameters>,
    ) -> Result<Response<OpenDrawerResponses>, Status> {
        if self
            .reads()?
            .values()
            .any(|(status, _)| *status == CommandStatus::Running)
        {
            return Err(Status::failed_precondition("a read is running"));
        }
        if let Some(angle) = self.spec.door_open_rad {
            self.move_and_wait("door", angle).await?;
        }
        self.move_and_wait("drawer", self.spec.drawer_open_m)
            .await?;
        Ok(Response::new(OpenDrawerResponses {}))
    }

    async fn close_drawer(
        &self,
        _: Request<CloseDrawerParameters>,
    ) -> Result<Response<CloseDrawerResponses>, Status> {
        self.move_and_wait("drawer", 0.0).await?;
        if self.spec.door_open_rad.is_some() {
            self.move_and_wait("door", 0.0).await?;
        }
        Ok(Response::new(CloseDrawerResponses {}))
    }

    async fn read(
        &self,
        request: Request<ReadParameters>,
    ) -> Result<Response<CommandConfirmation>, Status> {
        let Some(duration) = request.into_inner().duration else {
            return Err(Status::invalid_argument("duration is required"));
        };
        let read_time = duration.value;
        if read_time.is_nan() || read_time < 0.0 {
            return Err(Status::invalid_argument(format!(
                "duration {read_time} must be 0 or more"
            )));
        }
        if self.drawer().await? > 0.001 {
            return Err(Status::failed_precondition(
                "close the drawer before the read",
            ));
        }
        let id = Uuid::new_v4().to_string();
        self.reads()?
            .insert(id.clone(), (CommandStatus::Running, 0.0));

        let mut sim = self.sim.clone();
        let reads = Arc::clone(&self.reads);
        let task_id = id.clone();
        tokio::spawn(async move {
            let set = |status, progress| {
                if let Ok(mut reads) = reads.lock() {
                    reads.insert(task_id.clone(), (status, progress));
                }
            };
            let Ok(started) = sim_time(&mut sim).await else {
                set(CommandStatus::FinishedWithError, 0.0);
                return;
            };
            loop {
                let Ok(now) = sim_time(&mut sim).await else {
                    set(CommandStatus::FinishedWithError, 0.0);
                    return;
                };
                let progress = if read_time > 0.0 {
                    ((now - started) / read_time).min(1.0)
                } else {
                    1.0
                };
                if progress >= 1.0 {
                    set(CommandStatus::FinishedSuccessfully, 1.0);
                    return;
                }
                set(CommandStatus::Running, progress);
                tokio::time::sleep(TICK).await;
            }
        });

        Ok(Response::new(CommandConfirmation {
            command_execution_uuid: Some(CommandExecutionUuid { value: id }),
            lifetime_of_execution: None,
        }))
    }

    async fn read_info(
        &self,
        request: Request<CommandExecutionUuid>,
    ) -> Result<Response<Self::Read_InfoStream>, Status> {
        let id = request.into_inner().value;
        if !self.reads()?.contains_key(&id) {
            return Err(Status::not_found("read not found"));
        }
        let (tx, rx) = tokio::sync::mpsc::channel(16);
        let reads = Arc::clone(&self.reads);
        tokio::spawn(async move {
            loop {
                let Some((status, progress)) = reads.lock().ok().and_then(|r| r.get(&id).copied())
                else {
                    return;
                };
                let info = ExecutionInfo {
                    command_status: status as i32,
                    progress_info: Some(Real { value: progress }),
                    estimated_remaining_time: None,
                    updated_lifetime_of_execution: None,
                };
                if tx.send(Ok(info)).await.is_err() || status != CommandStatus::Running {
                    return;
                }
                tokio::time::sleep(TICK).await;
            }
        });
        Ok(Response::new(Box::pin(ReceiverStream::new(rx))))
    }

    async fn read_result(
        &self,
        request: Request<CommandExecutionUuid>,
    ) -> Result<Response<ReadResponses>, Status> {
        let id = request.into_inner().value;
        match self.reads()?.get(&id) {
            None => Err(Status::not_found("read not found")),
            Some((CommandStatus::FinishedSuccessfully, _)) => Ok(Response::new(ReadResponses {})),
            Some((CommandStatus::FinishedWithError, _)) => {
                Err(Status::aborted("the read failed: no sim clock"))
            }
            Some(_) => Err(Status::aborted("the read is still running")),
        }
    }

    async fn subscribe_drawer_open(
        &self,
        _: Request<SubscribeDrawerOpenParameters>,
    ) -> Result<Response<Self::Subscribe_DrawerOpenStream>, Status> {
        let (tx, rx) = tokio::sync::mpsc::channel(16);
        let mut sim = self.sim.clone();
        let joint = format!("{}/drawer", self.device_name);
        let open_at = self.spec.drawer_open_m - 0.001;
        tokio::spawn(async move {
            loop {
                let message = match sim
                    .get_joint(GetJointRequest {
                        joint: joint.clone(),
                    })
                    .await
                {
                    Ok(response) => Ok(SubscribeDrawerOpenResponses {
                        drawer_open: Some(Boolean {
                            value: response.into_inner().position >= open_at,
                        }),
                    }),
                    Err(status) => Err(status),
                };
                let failed = message.is_err();
                if tx.send(message).await.is_err() || failed {
                    return;
                }
                tokio::time::sleep(TICK).await;
            }
        });
        Ok(Response::new(Box::pin(ReceiverStream::new(rx))))
    }
}
