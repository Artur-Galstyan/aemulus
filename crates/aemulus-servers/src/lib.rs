use std::{sync::Arc, time::Duration};

use aemulus_proto::{
    sila2::{
        dev::arturgalstyan::{
            liquidhandlers::{
                pipetting::v1::pipetting_server::PipettingServer,
                starlet::v1::starlet_server::StarletServer,
                tiphandling::v1::tip_handling_server::TipHandlingServer,
            },
            readers::platereader::v1::plate_reader_server::PlateReaderServer,
            robots::pf400::v1::pf400_server::Pf400Server,
            shakers::shakercontroller::v1::shaker_controller_server::ShakerControllerServer,
            storage::platehotel::v1::plate_hotel_server::PlateHotelServer,
        },
        org::silastandard::core::silaservice::v1::si_la_service_server::SiLaServiceServer,
    },
    sim::v1::{GetTimeRequest, sim_service_client::SimServiceClient},
};
use clap::ValueEnum;
use tonic::{
    codec::CompressionEncoding,
    transport::{Channel, Server},
};
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

use crate::{
    devices::{
        hotel::sim::HotelSim, pf400::sim::Pf400Sim, reader::sim::ReaderSim, shaker::sim::ShakerSim,
        starlet::sim::StarletSim,
    },
    models::Kind,
    sila_service::{
        PF400, PIPETTING, PLATE_HOTEL, PLATE_READER, SHAKER_CONTROLLER, SILA_SERVICE, STARLET,
        SilaService, TIP_HANDLING,
    },
};

pub mod devices;
pub mod models;
mod sila_service;

pub async fn serve_sim(
    device_name: String,
    model: models::ModelIdentifier,
    sim_url: String,
    server_url: String,
    port: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    let sim = SimServiceClient::new(Channel::from_shared(sim_url)?.connect_lazy());
    let server_url = server_url.as_str();

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(|origin, _| {
            let origin = origin.as_bytes();
            origin.starts_with(b"http://localhost:") || origin.starts_with(b"http://127.0.0.1:")
        }))
        .allow_methods(Any)
        .allow_headers(Any)
        .expose_headers(Any);
    let mut server = Server::builder()
        .accept_http1(true)
        .layer(cors)
        .layer(tonic_web::GrpcWebLayer::new());

    let features = match model.kind() {
        Kind::Scara(_) => vec![SILA_SERVICE, PF400],
        Kind::Shaker(_) => vec![SILA_SERVICE, SHAKER_CONTROLLER],
        Kind::LiquidHandler(..) => vec![SILA_SERVICE, PIPETTING, STARLET, TIP_HANDLING],
        Kind::PlateReader(_) => vec![SILA_SERVICE, PLATE_READER],
        Kind::PlateHotel(_) => vec![SILA_SERVICE, PLATE_HOTEL],
    };

    let uuid = uuid::Uuid::new_v4().to_string();
    let mdns = mdns_sd::ServiceDaemon::new()?;
    let info = mdns_sd::ServiceInfo::new(
        "_sila._tcp.local.",
        &uuid,
        &format!("{uuid}.local."),
        "",
        port,
        &[
            ("version", env!("CARGO_PKG_VERSION")),
            ("server_name", device_name.as_str()),
            ("description", "aemulus simulation"),
        ][..],
    )?
    .enable_addr_auto();
    mdns.register(info)?;

    let sila_service = SiLaServiceServer::new(SilaService {
        name: device_name.clone().into(),
        server_type: model
            .to_possible_value()
            .map_or_else(String::new, |v| v.get_name().to_string()),
        uuid: uuid::Uuid::new_v4().to_string(),
        features,
    });

    let router = match model.kind() {
        Kind::PlateHotel(spec) => server.add_service(
            PlateHotelServer::new(HotelSim {
                sim,
                device_name,
                spec,
            })
            .accept_compressed(CompressionEncoding::Gzip),
        ),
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
        Kind::PlateReader(spec) => server.add_service(
            PlateReaderServer::new(ReaderSim {
                sim,
                device_name,
                spec,
                reads: Arc::default(),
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

    router
        .add_service(sila_service)
        .serve(format!("{server_url}:{port}").parse()?)
        .await?;
    Ok(())
}

pub fn start_sim_server(
    device_name: String,
    model: models::ModelIdentifier,
    sim_url: String,
    server_url: String,
    port: u16,
) -> std::io::Result<()> {
    let runtime = tokio::runtime::Runtime::new()?;

    std::thread::spawn(move || {
        let result: Result<(), Box<dyn std::error::Error>> = runtime
            .block_on(async { serve_sim(device_name, model, sim_url, server_url, port).await });
        if let Err(e) = result {
            tracing::error!("sim server error: {e}");
        }
    });

    Ok(())
}
