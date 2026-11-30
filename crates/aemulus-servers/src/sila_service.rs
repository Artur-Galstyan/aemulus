use std::sync::Mutex;

use aemulus_proto::{
    features,
    sila2::org::silastandard::{
        String as SilaString,
        core::silaservice::v1::{
            GetFeatureDefinitionParameters, GetFeatureDefinitionResponses,
            GetImplementedFeaturesParameters, GetImplementedFeaturesResponses,
            GetServerDescriptionParameters, GetServerDescriptionResponses, GetServerNameParameters,
            GetServerNameResponses, GetServerTypeParameters, GetServerTypeResponses,
            GetServerUuidParameters, GetServerUuidResponses, GetServerVendorUrlParameters,
            GetServerVendorUrlResponses, GetServerVersionParameters, GetServerVersionResponses,
            SetServerNameParameters, SetServerNameResponses, si_la_service_server::SiLaService,
        },
    },
};
use tonic::{Request, Response, Status};

/// A feature as (fully qualified identifier, feature definition XML).
pub(crate) type Feature = (&'static str, &'static str);

pub(crate) const SILA_SERVICE: Feature = (
    "org.silastandard/core/SiLAService/v1",
    features::SILA_SERVICE,
);
pub(crate) const PF400: Feature = ("dev.arturgalstyan/robots/Pf400/v1", features::PF400);
pub(crate) const SHAKER_CONTROLLER: Feature = (
    "dev.arturgalstyan/shakers/ShakerController/v1",
    features::SHAKER_CONTROLLER,
);
pub(crate) const PIPETTING: Feature = (
    "dev.arturgalstyan/liquidhandlers/Pipetting/v1",
    features::PIPETTING,
);
pub(crate) const STARLET: Feature = (
    "dev.arturgalstyan/liquidhandlers/Starlet/v1",
    features::STARLET,
);
pub(crate) const PLATE_READER: Feature = (
    "dev.arturgalstyan/readers/PlateReader/v1",
    features::PLATE_READER,
);
pub(crate) const TIP_HANDLING: Feature = (
    "dev.arturgalstyan/liquidhandlers/TipHandling/v1",
    features::TIP_HANDLING,
);

pub(crate) const PLATE_HOTEL: Feature = (
    "dev.arturgalstyan/storage/PlateHotel/v1",
    features::PLATE_HOTEL,
);

pub(crate) struct SilaService {
    pub(crate) name: Mutex<String>,
    pub(crate) server_type: String,
    pub(crate) uuid: String,
    pub(crate) features: Vec<Feature>,
}

fn text(value: impl Into<String>) -> Option<SilaString> {
    Some(SilaString {
        value: value.into(),
    })
}

#[tonic::async_trait]
impl SiLaService for SilaService {
    async fn get_feature_definition(
        &self,
        request: Request<GetFeatureDefinitionParameters>,
    ) -> Result<Response<GetFeatureDefinitionResponses>, Status> {
        let id = request
            .into_inner()
            .feature_identifier
            .unwrap_or_default()
            .value;
        let Some((_, xml)) = self.features.iter().find(|(feature, _)| *feature == id) else {
            return Err(Status::invalid_argument(format!(
                "feature {id} is not implemented"
            )));
        };
        Ok(Response::new(GetFeatureDefinitionResponses {
            feature_definition: text(*xml),
        }))
    }

    async fn set_server_name(
        &self,
        request: Request<SetServerNameParameters>,
    ) -> Result<Response<SetServerNameResponses>, Status> {
        let name = request.into_inner().server_name.unwrap_or_default().value;
        *self
            .name
            .lock()
            .map_err(|_| Status::internal("server name lock poisoned"))? = name;
        Ok(Response::new(SetServerNameResponses {}))
    }

    async fn get_server_name(
        &self,
        _: Request<GetServerNameParameters>,
    ) -> Result<Response<GetServerNameResponses>, Status> {
        let name = self
            .name
            .lock()
            .map_err(|_| Status::internal("server name lock poisoned"))?;
        Ok(Response::new(GetServerNameResponses {
            server_name: text(name.as_str()),
        }))
    }

    async fn get_server_type(
        &self,
        _: Request<GetServerTypeParameters>,
    ) -> Result<Response<GetServerTypeResponses>, Status> {
        Ok(Response::new(GetServerTypeResponses {
            server_type: text(&self.server_type),
        }))
    }

    async fn get_server_uuid(
        &self,
        _: Request<GetServerUuidParameters>,
    ) -> Result<Response<GetServerUuidResponses>, Status> {
        Ok(Response::new(GetServerUuidResponses {
            server_uuid: text(&self.uuid),
        }))
    }

    async fn get_server_description(
        &self,
        _: Request<GetServerDescriptionParameters>,
    ) -> Result<Response<GetServerDescriptionResponses>, Status> {
        Ok(Response::new(GetServerDescriptionResponses {
            server_description: text(format!("aemulus simulation of a {}", self.server_type)),
        }))
    }

    async fn get_server_version(
        &self,
        _: Request<GetServerVersionParameters>,
    ) -> Result<Response<GetServerVersionResponses>, Status> {
        Ok(Response::new(GetServerVersionResponses {
            server_version: text(env!("CARGO_PKG_VERSION")),
        }))
    }

    async fn get_server_vendor_url(
        &self,
        _: Request<GetServerVendorUrlParameters>,
    ) -> Result<Response<GetServerVendorUrlResponses>, Status> {
        Ok(Response::new(GetServerVendorUrlResponses {
            server_vendor_url: text(env!("CARGO_PKG_REPOSITORY")),
        }))
    }

    async fn get_implemented_features(
        &self,
        _: Request<GetImplementedFeaturesParameters>,
    ) -> Result<Response<GetImplementedFeaturesResponses>, Status> {
        Ok(Response::new(GetImplementedFeaturesResponses {
            implemented_features: self
                .features
                .iter()
                .map(|(id, _)| SilaString {
                    value: id.to_string(),
                })
                .collect(),
        }))
    }
}
