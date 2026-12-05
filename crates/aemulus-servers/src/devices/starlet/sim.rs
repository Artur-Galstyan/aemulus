use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

use aemulus_proto::{
    sila2::{
        dev::arturgalstyan::liquidhandlers::{
            pipetting::v1::{
                AspirateParameters, AspirateResponses, DispenseParameters, DispenseResponses,
                GetChannelCountParameters, GetChannelCountResponses, pipetting_server::Pipetting,
            },
            starlet::v1::{
                MoveEjectParameters, MoveEjectResponses, MovePlungerParameters,
                MovePlungerResponses, MoveXParameters, MoveXResponses, MoveYParameters,
                MoveYResponses, MoveZParameters, MoveZResponses, SubscribeEjectPositionsParameters,
                SubscribeEjectPositionsResponses, SubscribePlungerPositionsParameters,
                SubscribePlungerPositionsResponses, SubscribePositionXParameters,
                SubscribePositionXResponses, SubscribePositionsYParameters,
                SubscribePositionsYResponses, SubscribePositionsZParameters,
                SubscribePositionsZResponses, starlet_server::Starlet,
            },
            tiphandling::v1::{
                DropTipParameters, DropTipResponses, PickUpTipParameters, PickUpTipResponses,
                tip_handling_server::TipHandling,
            },
        },
        org::silastandard::{
            CommandConfirmation, CommandExecutionUuid, ExecutionInfo, Integer, Real,
            execution_info::CommandStatus,
        },
    },
    sim::v1::{
        GetBodiesRequest, GetEqualityRequest, GetJointRequest, SetActuatorRequest,
        SetBodyPoseRequest, SetEqualityRequest, SetGravcompRequest,
        sim_service_client::SimServiceClient,
    },
};
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status, transport::Channel};
use tracing::info;
use uuid::Uuid;

use crate::{
    devices::check,
    models::{GantrySpec, PipettingSpec, TipHandlingSpec},
};

type Moves = Arc<Mutex<HashMap<String, (CommandStatus, f64, Option<String>)>>>;

#[derive(Default)]
pub(crate) struct Tips {
    attached: HashMap<i64, String>,
    ejected: HashSet<String>,
}

pub(crate) struct StarletSim {
    pub(crate) sim: SimServiceClient<Channel>,
    pub(crate) moves: Moves,
    pub(crate) tips: Arc<Mutex<Tips>>,
    pub(crate) device_name: String,
    pub(crate) gantry_spec: GantrySpec,
    pub(crate) pipetting_spec: PipettingSpec,
    pub(crate) tip_handling_spec: TipHandlingSpec,
}

fn reals(values: Vec<f64>) -> Vec<Real> {
    values.into_iter().map(|value| Real { value }).collect()
}

fn channel_index(channel: Option<Integer>, channel_count: i64) -> Result<i64, tonic::Status> {
    let Some(channel) = channel else {
        return Err(tonic::Status::invalid_argument("channel is required"));
    };
    if !(0..channel_count).contains(&channel.value) {
        return Err(tonic::Status::invalid_argument(format!(
            "channel must be between 0 and {}",
            channel_count - 1
        )));
    }
    Ok(channel.value)
}

const MOVE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

impl StarletSim {
    fn channel_axes(&self, axis: &str) -> Vec<String> {
        (0..self.pipetting_spec.channel_count)
            .map(|channel| format!("{axis}{channel}"))
            .collect()
    }

    /// Streams the positions of `axes` every 100 ms, mapped to a response by `make`.
    fn watch<T, F>(&self, axes: Vec<String>, make: F) -> tonic::codegen::BoxStream<T>
    where
        T: Send + 'static,
        F: Fn(Vec<f64>) -> T + Send + 'static,
    {
        let (tx, rx) = tokio::sync::mpsc::channel(16);
        let mut sim = self.sim.clone();
        let device_name = self.device_name.clone();
        tokio::spawn(async move {
            loop {
                let mut values = Vec::with_capacity(axes.len());
                for axis in &axes {
                    let joint = format!("{device_name}/{axis}");
                    match sim.get_joint(GetJointRequest { joint }).await {
                        Ok(response) => values.push(response.into_inner().position),
                        Err(status) => {
                            let _ = tx.send(Err(status)).await;
                            return;
                        }
                    }
                }
                if tx.send(Ok(make(values))).await.is_err() {
                    return;
                }
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        });
        Box::pin(ReceiverStream::new(rx))
    }

    async fn has_tip(&self, channel: i64) -> Result<bool, Status> {
        let equality = format!("{}/tip_weld_{channel}", self.device_name);
        let response = self
            .sim
            .clone()
            .get_equality(GetEqualityRequest { equality })
            .await?;
        Ok(response.into_inner().active)
    }

    fn tips(&self) -> Result<std::sync::MutexGuard<'_, Tips>, Status> {
        self.tips
            .lock()
            .map_err(|_| Status::internal("failed to lock tips"))
    }

    async fn attach_tip(&self, channel: i64) -> Result<(), Status> {
        let mut sim = self.sim.clone();
        let pipette_name = format!("{}/pipette{channel}", self.device_name);
        let pipette = sim
            .get_bodies(GetBodiesRequest {
                contains: pipette_name.clone(),
            })
            .await?
            .into_inner()
            .bodies
            .into_iter()
            .find(|body| body.name == pipette_name)
            .ok_or_else(|| Status::not_found("pipette body not found"))?;
        let candidates = sim
            .get_bodies(GetBodiesRequest {
                contains: "/tip_".to_string(),
            })
            .await?
            .into_inner()
            .bodies;
        let tip = {
            let tips = self.tips()?;
            candidates.into_iter().find(|tip| {
                !tips.ejected.contains(&tip.name)
                    && !tips.attached.values().any(|name| *name == tip.name)
                    && (tip.pos[0] - pipette.pos[0]).hypot(tip.pos[1] - pipette.pos[1]) <= 0.003
                    && (tip.pos[2] - pipette.pos[2]).abs() <= 0.004
            })
        };
        let Some(tip) = tip else { return Ok(()) };
        sim.set_body_pose(SetBodyPoseRequest {
            body: tip.name.clone(),
            pos: pipette.pos,
            quat: pipette.quat,
        })
        .await?;
        sim.set_equality(SetEqualityRequest {
            equality: format!("{}/tip_weld_{channel}", self.device_name),
            active: true,
            body2: tip.name.clone(),
        })
        .await?;
        self.tips()?.attached.insert(channel, tip.name);
        Ok(())
    }

    async fn release_tip(&self, channel: i64) -> Result<(), Status> {
        let mut sim = self.sim.clone();
        sim.set_equality(SetEqualityRequest {
            equality: format!("{}/tip_weld_{channel}", self.device_name),
            active: false,
            body2: String::new(),
        })
        .await?;
        let tip = self.tips()?.attached.remove(&channel);
        if let Some(tip) = tip {
            sim.set_gravcomp(SetGravcompRequest {
                body: tip.clone(),
                value: 0.0,
            })
            .await?;
            self.tips()?.ejected.insert(tip);
        }
        Ok(())
    }

    async fn joint_position(&self, axis: &str) -> Result<f64, Status> {
        let joint = format!("{}/{axis}", self.device_name);
        let response = self
            .sim
            .clone()
            .get_joint(GetJointRequest { joint })
            .await?;
        Ok(response.into_inner().position)
    }

    async fn move_and_wait(&self, axis: &str, target: f64) -> Result<(), Status> {
        let mut sim = self.sim.clone();
        let joint = format!("{}/{axis}", self.device_name);
        sim.set_actuator(SetActuatorRequest {
            actuator: joint.clone(),
            value: target,
        })
        .await?;

        let wait = async {
            loop {
                let position = self.joint_position(axis).await?;
                if (position - target).abs() < 0.001 {
                    return Ok(());
                }
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        };
        tokio::time::timeout(MOVE_TIMEOUT, wait)
            .await
            .map_err(|_| Status::deadline_exceeded(format!("{axis} did not reach {target}")))?
    }

    async fn move_plunger_by(
        &self,
        channel: Option<Integer>,
        volume: Option<Real>,
        direction: f64,
    ) -> Result<(), Status> {
        let channel = channel_index(channel, self.pipetting_spec.channel_count)?;
        if !self.has_tip(channel).await? {
            return Err(Status::failed_precondition("channel has no tip"));
        }
        let Some(volume) = volume.filter(|v| v.value > 0.0) else {
            return Err(Status::invalid_argument("volume must be more than 0"));
        };
        let axis = format!("plunger{channel}");
        let current = self.joint_position(&axis).await?;
        let target = current + direction * volume.value / self.pipetting_spec.plunger_ul_per_m;
        let max = self.pipetting_spec.plunger_max_m;
        if !(-0.001..=max + 0.001).contains(&target) {
            return Err(Status::out_of_range("volume is out of the plunger range"));
        }
        self.move_and_wait(&axis, target.clamp(0.0, max)).await
    }

    async fn start_move(
        &self,
        axis: String,
        target: f64,
    ) -> Result<tonic::Response<CommandConfirmation>, tonic::Status> {
        let mut sim = self.sim.clone();
        let joint_name = format!("{}/{}", self.device_name, axis);

        let get_start_pos_request = GetJointRequest {
            joint: joint_name.clone(),
        };
        let get_start_pos_response = sim.get_joint(get_start_pos_request).await?;
        let start_pos = get_start_pos_response.into_inner().position;

        info!("Request {axis} position: {target}");
        let set_actuator_request = SetActuatorRequest {
            actuator: joint_name.clone(),
            value: target,
        };
        sim.set_actuator(set_actuator_request).await?;

        let move_uuid = Uuid::new_v4();
        let id = move_uuid.to_string();
        {
            let Ok(mut moves) = self.moves.lock() else {
                return Err(tonic::Status::internal("failed to lock moves"));
            };
            moves.insert(id.clone(), (CommandStatus::Running, 0.0, None));
        }

        let moves = Arc::clone(&self.moves);
        tokio::spawn(async move {
            let set = |status, progress, message| {
                if let Ok(mut moves) = moves.lock() {
                    moves.insert(id.clone(), (status, progress, message));
                }
            };
            let total = (target - start_pos).abs();
            let wait = async {
                loop {
                    let request = GetJointRequest {
                        joint: joint_name.clone(),
                    };
                    let response = match sim.get_joint(request).await {
                        Ok(response) => response,
                        Err(status) => {
                            set(
                                CommandStatus::FinishedWithError,
                                0.0,
                                Some(status.message().to_string()),
                            );
                            return;
                        }
                    };
                    let current = response.into_inner().position;
                    let progress = if total > 0.0 {
                        (1.0 - (target - current).abs() / total).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    if (current - target).abs() < 0.001 {
                        set(CommandStatus::FinishedSuccessfully, progress, None);
                        return;
                    }
                    set(CommandStatus::Running, progress, None);
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                }
            };
            if tokio::time::timeout(MOVE_TIMEOUT, wait).await.is_err() {
                set(
                    CommandStatus::FinishedWithError,
                    0.0,
                    Some("move timed out".to_string()),
                );
            }
        });

        Ok(tonic::Response::new(CommandConfirmation {
            command_execution_uuid: Some(CommandExecutionUuid {
                value: move_uuid.to_string(),
            }),
            lifetime_of_execution: None,
        }))
    }

    fn move_info(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<tonic::codegen::BoxStream<ExecutionInfo>>, tonic::Status> {
        let (tx, rx) = tokio::sync::mpsc::channel(16);
        let moves = Arc::clone(&self.moves);
        let id = request.into_inner().value;

        if let Ok(moves) = moves.lock()
            && !moves.contains_key(&id)
        {
            return Err(tonic::Status::not_found("move not found"));
        }

        tokio::spawn(async move {
            loop {
                let (state, progress) = {
                    let Ok(moves) = moves.lock() else { break };
                    let Some(row) = moves.get(&id) else { break };
                    (row.0, row.1)
                };

                let message = ExecutionInfo {
                    command_status: state as i32,
                    estimated_remaining_time: None,
                    updated_lifetime_of_execution: None,
                    progress_info: Some(Real { value: progress }),
                };

                if tx.send(Ok(message)).await.is_err() {
                    break;
                }
                if state == CommandStatus::FinishedSuccessfully
                    || state == CommandStatus::FinishedWithError
                {
                    break;
                }

                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        });

        Ok(Response::new(Box::pin(ReceiverStream::new(rx))))
    }

    fn move_result<R: Default>(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<R>, tonic::Status> {
        let id = request.into_inner().value;
        let Ok(moves) = self.moves.lock() else {
            return Err(tonic::Status::internal("failed to lock moves"));
        };

        let Some((state, _, message)) = moves.get(&id) else {
            return Err(tonic::Status::not_found("move not found"));
        };
        let msg = message.as_deref().unwrap_or("move failed");
        match state {
            CommandStatus::FinishedSuccessfully => Ok(Response::new(R::default())),
            CommandStatus::FinishedWithError => Err(tonic::Status::aborted(msg)),
            _ => Err(tonic::Status::aborted("move is still running")),
        }
    }
}

#[tonic::async_trait]
impl Starlet for StarletSim {
    type MoveX_InfoStream = tonic::codegen::BoxStream<ExecutionInfo>;
    type MoveY_InfoStream = tonic::codegen::BoxStream<ExecutionInfo>;
    type MoveZ_InfoStream = tonic::codegen::BoxStream<ExecutionInfo>;
    type MovePlunger_InfoStream = tonic::codegen::BoxStream<ExecutionInfo>;
    type MoveEject_InfoStream = tonic::codegen::BoxStream<ExecutionInfo>;
    type Subscribe_PositionXStream = tonic::codegen::BoxStream<SubscribePositionXResponses>;
    type Subscribe_PositionsYStream = tonic::codegen::BoxStream<SubscribePositionsYResponses>;
    type Subscribe_PositionsZStream = tonic::codegen::BoxStream<SubscribePositionsZResponses>;
    type Subscribe_PlungerPositionsStream =
        tonic::codegen::BoxStream<SubscribePlungerPositionsResponses>;
    type Subscribe_EjectPositionsStream =
        tonic::codegen::BoxStream<SubscribeEjectPositionsResponses>;

    async fn move_x(
        &self,
        request: tonic::Request<MoveXParameters>,
    ) -> Result<tonic::Response<CommandConfirmation>, tonic::Status> {
        info!("Got move_x request");
        let Some(position) = request.into_inner().position else {
            return Err(tonic::Status::invalid_argument("position is required"));
        };
        check("position", position.value, self.gantry_spec.x_m)?;
        self.start_move("x".to_string(), position.value).await
    }

    async fn move_x_info(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<Self::MoveX_InfoStream>, tonic::Status> {
        self.move_info(request)
    }

    async fn move_x_result(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<MoveXResponses>, tonic::Status> {
        self.move_result(request)
    }

    async fn move_y(
        &self,
        request: tonic::Request<MoveYParameters>,
    ) -> Result<tonic::Response<CommandConfirmation>, tonic::Status> {
        info!("Got move_y request");
        let params = request.into_inner();
        let channel = channel_index(params.channel, self.pipetting_spec.channel_count)?;
        let Some(position) = params.position else {
            return Err(tonic::Status::invalid_argument("position is required"));
        };
        check("position", position.value, self.gantry_spec.y_m)?;
        self.start_move(format!("y{channel}"), position.value).await
    }

    async fn move_y_info(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<Self::MoveY_InfoStream>, tonic::Status> {
        self.move_info(request)
    }

    async fn move_y_result(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<MoveYResponses>, tonic::Status> {
        self.move_result(request)
    }

    async fn move_z(
        &self,
        request: tonic::Request<MoveZParameters>,
    ) -> Result<tonic::Response<CommandConfirmation>, tonic::Status> {
        info!("Got move_z request");
        let params = request.into_inner();
        let channel = channel_index(params.channel, self.pipetting_spec.channel_count)?;
        let Some(position) = params.position else {
            return Err(tonic::Status::invalid_argument("position is required"));
        };
        check("position", position.value, self.gantry_spec.z_m)?;
        self.start_move(format!("z{channel}"), position.value).await
    }

    async fn move_z_info(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<Self::MoveZ_InfoStream>, tonic::Status> {
        self.move_info(request)
    }

    async fn move_z_result(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<MoveZResponses>, tonic::Status> {
        self.move_result(request)
    }

    async fn move_plunger(
        &self,
        request: tonic::Request<MovePlungerParameters>,
    ) -> Result<tonic::Response<CommandConfirmation>, tonic::Status> {
        info!("Got move_plunger request");
        let params = request.into_inner();
        let channel = channel_index(params.channel, self.pipetting_spec.channel_count)?;
        let Some(position) = params.position else {
            return Err(tonic::Status::invalid_argument("position is required"));
        };
        check(
            "position",
            position.value,
            (0.0, self.pipetting_spec.plunger_max_m),
        )?;
        self.start_move(format!("plunger{channel}"), position.value)
            .await
    }

    async fn move_plunger_info(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<Self::MovePlunger_InfoStream>, tonic::Status> {
        self.move_info(request)
    }

    async fn move_plunger_result(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<MovePlungerResponses>, tonic::Status> {
        self.move_result(request)
    }

    async fn move_eject(
        &self,
        request: tonic::Request<MoveEjectParameters>,
    ) -> Result<tonic::Response<CommandConfirmation>, tonic::Status> {
        info!("Got move_eject request");
        let params = request.into_inner();
        let channel = channel_index(params.channel, self.pipetting_spec.channel_count)?;
        let Some(position) = params.position else {
            return Err(tonic::Status::invalid_argument("position is required"));
        };
        check(
            "position",
            position.value,
            (0.0, self.tip_handling_spec.eject_stroke_m),
        )?;
        self.start_move(format!("eject{channel}"), position.value)
            .await
    }

    async fn move_eject_info(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<Self::MoveEject_InfoStream>, tonic::Status> {
        self.move_info(request)
    }

    async fn move_eject_result(
        &self,
        request: tonic::Request<CommandExecutionUuid>,
    ) -> Result<tonic::Response<MoveEjectResponses>, tonic::Status> {
        self.move_result(request)
    }

    async fn subscribe_position_x(
        &self,
        _request: Request<SubscribePositionXParameters>,
    ) -> Result<Response<Self::Subscribe_PositionXStream>, Status> {
        Ok(Response::new(self.watch(vec!["x".to_string()], |v| {
            SubscribePositionXResponses {
                position_x: Some(Real { value: v[0] }),
            }
        })))
    }

    async fn subscribe_positions_y(
        &self,
        _request: Request<SubscribePositionsYParameters>,
    ) -> Result<Response<Self::Subscribe_PositionsYStream>, Status> {
        Ok(Response::new(self.watch(self.channel_axes("y"), |v| {
            SubscribePositionsYResponses {
                positions_y: reals(v),
            }
        })))
    }

    async fn subscribe_positions_z(
        &self,
        _request: Request<SubscribePositionsZParameters>,
    ) -> Result<Response<Self::Subscribe_PositionsZStream>, Status> {
        Ok(Response::new(self.watch(self.channel_axes("z"), |v| {
            SubscribePositionsZResponses {
                positions_z: reals(v),
            }
        })))
    }

    async fn subscribe_plunger_positions(
        &self,
        _request: Request<SubscribePlungerPositionsParameters>,
    ) -> Result<Response<Self::Subscribe_PlungerPositionsStream>, Status> {
        Ok(Response::new(self.watch(
            self.channel_axes("plunger"),
            |v| SubscribePlungerPositionsResponses {
                plunger_positions: reals(v),
            },
        )))
    }

    async fn subscribe_eject_positions(
        &self,
        _request: Request<SubscribeEjectPositionsParameters>,
    ) -> Result<Response<Self::Subscribe_EjectPositionsStream>, Status> {
        Ok(Response::new(self.watch(self.channel_axes("eject"), |v| {
            SubscribeEjectPositionsResponses {
                eject_positions: reals(v),
            }
        })))
    }
}

#[tonic::async_trait]
impl Pipetting for StarletSim {
    async fn aspirate(
        &self,
        request: Request<AspirateParameters>,
    ) -> Result<Response<AspirateResponses>, Status> {
        let params = request.into_inner();
        self.move_plunger_by(params.channel, params.volume, 1.0)
            .await?;
        Ok(Response::new(AspirateResponses {}))
    }

    async fn dispense(
        &self,
        request: Request<DispenseParameters>,
    ) -> Result<Response<DispenseResponses>, Status> {
        let params = request.into_inner();
        self.move_plunger_by(params.channel, params.volume, -1.0)
            .await?;
        Ok(Response::new(DispenseResponses {}))
    }

    async fn get_channel_count(
        &self,
        _request: Request<GetChannelCountParameters>,
    ) -> Result<Response<GetChannelCountResponses>, Status> {
        Ok(Response::new(GetChannelCountResponses {
            channel_count: Some(Integer {
                value: self.pipetting_spec.channel_count,
            }),
        }))
    }
}

#[tonic::async_trait]
impl TipHandling for StarletSim {
    async fn pick_up_tip(
        &self,
        request: Request<PickUpTipParameters>,
    ) -> Result<Response<PickUpTipResponses>, Status> {
        let channel = channel_index(
            request.into_inner().channel,
            self.pipetting_spec.channel_count,
        )?;

        if self.has_tip(channel).await? {
            return Err(Status::failed_precondition("channel already has a tip"));
        }
        let axis = format!("z{channel}");
        let start = self.joint_position(&axis).await?;
        self.move_and_wait(&axis, start - self.tip_handling_spec.pickup_stroke_m)
            .await?;
        self.attach_tip(channel).await?;
        self.move_and_wait(&axis, start).await?;
        if !self.has_tip(channel).await? {
            return Err(Status::not_found("no tip below the channel"));
        }
        Ok(Response::new(PickUpTipResponses {}))
    }

    async fn drop_tip(
        &self,
        request: Request<DropTipParameters>,
    ) -> Result<Response<DropTipResponses>, Status> {
        let channel = channel_index(
            request.into_inner().channel,
            self.pipetting_spec.channel_count,
        )?;
        if !self.has_tip(channel).await? {
            return Err(Status::failed_precondition("channel has no tip"));
        }

        let axis = format!("eject{channel}");
        self.move_and_wait(&axis, self.tip_handling_spec.eject_stroke_m)
            .await?;
        self.release_tip(channel).await?;
        self.move_and_wait(&axis, 0.0).await?;
        if self.has_tip(channel).await? {
            return Err(Status::aborted("tip did not come off the channel"));
        }
        Ok(Response::new(DropTipResponses {}))
    }
}
