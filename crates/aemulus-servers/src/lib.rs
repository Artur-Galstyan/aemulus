use std::sync::Arc;

use aemulus_proto::{
    sila2::dev::arturgalstyan::{
        liquidhandlers::{
            pipetting::v1::pipetting_server::PipettingServer,
            starlet::v1::starlet_server::StarletServer,
            tiphandling::v1::tip_handling_server::TipHandlingServer,
        },
        robots::pf400::v1::pf400_server::Pf400Server,
        shakers::shakercontroller::v1::shaker_controller_server::ShakerControllerServer,
    },
    sim::v1::sim_service_client::SimServiceClient,
};
use tonic::{
    codec::CompressionEncoding,
    transport::{Channel, Server},
};

use crate::{
    devices::{pf400::sim::Pf400Sim, shaker::sim::ShakerSim, starlet::sim::StarletSim},
    models::Kind,
};

pub mod devices;
pub mod models;

pub async fn serve_sim(
    device_name: String,
    model: models::ModelIdentifier,
    port: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    let sim = SimServiceClient::new(Channel::from_static("http://127.0.0.1:50051").connect_lazy());
    let mut server = Server::builder()
        .accept_http1(true)
        .layer(tonic_web::GrpcWebLayer::new());

    let router = match model.kind() {
        Kind::Scara(spec) => server.add_service(
            Pf400Server::new(Pf400Sim {
                sim,
                moves: Arc::default(),
                device_name,
                spec,
            })
            .accept_compressed(CompressionEncoding::Gzip),
        ),
        Kind::Shaker(spec) => server.add_service(
            ShakerControllerServer::new(ShakerSim {
                sim,
                device_name,
                spec,
            })
            .accept_compressed(CompressionEncoding::Gzip),
        ),

        Kind::LiquidHandler(gantry_spec, pipetting_spec, tip_handling_spec) => {
            let starlet = Arc::new(StarletSim {
                sim,
                moves: Arc::default(),
                device_name,
                gantry_spec,
                pipetting_spec,
                tip_handling_spec,
            });
            server
                .add_service(
                    PipettingServer::from_arc(Arc::clone(&starlet))
                        .accept_compressed(CompressionEncoding::Gzip),
                )
                .add_service(
                    StarletServer::from_arc(Arc::clone(&starlet))
                        .accept_compressed(CompressionEncoding::Gzip),
                )
                .add_service(
                    TipHandlingServer::from_arc(Arc::clone(&starlet))
                        .accept_compressed(CompressionEncoding::Gzip),
                )
        }
    };

    router.serve(format!("127.0.0.1:{port}").parse()?).await?;
    Ok(())
}

pub fn start_sim_server(
    device_name: String,
    model: models::ModelIdentifier,
    port: u16,
) -> std::io::Result<()> {
    let runtime = tokio::runtime::Runtime::new()?;

    std::thread::spawn(move || {
        let result: Result<(), Box<dyn std::error::Error>> =
            runtime.block_on(async { serve_sim(device_name, model, port).await });
        if let Err(e) = result {
            tracing::error!("sim server error: {e}");
        }
    });

    Ok(())
}
