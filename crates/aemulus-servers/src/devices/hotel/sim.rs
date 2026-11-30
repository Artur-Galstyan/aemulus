use std::time::Duration;

use aemulus_proto::{
    sila2::{
        dev::arturgalstyan::storage::platehotel::v1::{
            CloseDoorParameters, CloseDoorResponses, OpenDoorParameters, OpenDoorResponses,
            SubscribeDoorOpenParameters, SubscribeDoorOpenResponses, SubscribeOccupiedParameters,
            SubscribeOccupiedResponses, plate_hotel_server::PlateHotel,
        },
        org::silastandard::Boolean,
    },
    sim::v1::{
        GetJointRequest, GetSensorRequest, SetActuatorRequest, sim_service_client::SimServiceClient,
    },
};
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status, codegen::BoxStream, transport::Channel};

use crate::{
    devices::{TICK, move_and_wait, position},
    models::{HotelSpec, ShakerSpec},
};

pub(crate) struct HotelSim {
    pub sim: SimServiceClient<Channel>,
    pub device_name: String,
    pub spec: HotelSpec,
}

const DOOR_TIMEOUT: Duration = Duration::from_secs(10);

#[tonic::async_trait]
impl PlateHotel for HotelSim {
    type Subscribe_DoorOpenStream = BoxStream<SubscribeDoorOpenResponses>;
    type Subscribe_OccupiedStream = BoxStream<SubscribeOccupiedResponses>;

    async fn open_door(
        &self,
        _request: Request<OpenDoorParameters>,
    ) -> Result<Response<OpenDoorResponses>, Status> {
        let actuator = format!("{}/door", self.device_name);
        move_and_wait(&self.sim, &actuator, self.spec.door_open_m, DOOR_TIMEOUT).await?;
        Ok(Response::new(OpenDoorResponses {}))
    }

    async fn close_door(
        &self,
        _request: Request<CloseDoorParameters>,
    ) -> Result<Response<CloseDoorResponses>, Status> {
        let actuator = format!("{}/door", self.device_name);
        move_and_wait(&self.sim, &actuator, 0.0, DOOR_TIMEOUT).await?;
        Ok(Response::new(CloseDoorResponses {}))
    }

    async fn subscribe_door_open(
        &self,
        request: Request<(SubscribeDoorOpenParameters)>,
    ) -> Result<Response<Self::Subscribe_DoorOpenStream>, Status> {
        let (tx, rx) = tokio::sync::mpsc::channel(16);
        let mut sim = self.sim.clone();
        let joint = format!("{}/door", self.device_name);
        let open_at = self.spec.door_open_m - 0.001;
        tokio::spawn(async move {
            loop {
                let message = match sim
                    .get_joint(GetJointRequest {
                        joint: joint.clone(),
                    })
                    .await
                {
                    Ok(response) => Ok(SubscribeDoorOpenResponses {
                        door_open: Some(Boolean {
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

    async fn subscribe_occupied(
        &self,
        _request: Request<(SubscribeOccupiedParameters)>,
    ) -> Result<Response<Self::Subscribe_OccupiedStream>, Status> {
        async fn occupied(
            sim: &mut SimServiceClient<Channel>,
            device_name: &str,
            slots: usize,
        ) -> Result<SubscribeOccupiedResponses, Status> {
            let mut occupied = Vec::with_capacity(slots);
            for slot in 1..=slots {
                let sensor = format!("{device_name}/slot_{slot}");
                let values = sim
                    .get_sensor(GetSensorRequest { sensor })
                    .await?
                    .into_inner()
                    .values;
                occupied.push(Boolean {
                    value: values.first().is_some_and(|v| *v > 0.0),
                });
            }
            Ok(SubscribeOccupiedResponses { occupied })
        }

        let (tx, rx) = tokio::sync::mpsc::channel(16);
        let mut sim = self.sim.clone();
        let slots = self.spec.slots;
        let device_name = self.device_name.clone();

        tokio::spawn(async move {
            loop {
                let message = occupied(&mut sim, &device_name, slots).await;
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
