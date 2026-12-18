// @generated
/// Generated client implementations.
pub mod sim_service_client {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    use tonic::codegen::http::Uri;
    ///
    #[derive(Debug, Clone)]
    pub struct SimServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl SimServiceClient<tonic::transport::Channel> {
        /// Attempt to create a new client by connecting to a given endpoint.
        pub async fn connect<D>(dst: D) -> Result<Self, tonic::transport::Error>
        where
            D: TryInto<tonic::transport::Endpoint>,
            D::Error: Into<StdError>,
        {
            let conn = tonic::transport::Endpoint::new(dst)?.connect().await?;
            Ok(Self::new(conn))
        }
    }
    impl<T> SimServiceClient<T>
    where
        T: tonic::client::GrpcService<tonic::body::Body>,
        T::Error: Into<StdError>,
        T::ResponseBody: Body<Data = Bytes> + std::marker::Send + 'static,
        <T::ResponseBody as Body>::Error: Into<StdError> + std::marker::Send,
    {
        pub fn new(inner: T) -> Self {
            let inner = tonic::client::Grpc::new(inner);
            Self { inner }
        }
        pub fn with_origin(inner: T, origin: Uri) -> Self {
            let inner = tonic::client::Grpc::with_origin(inner, origin);
            Self { inner }
        }
        pub fn with_interceptor<F>(
            inner: T,
            interceptor: F,
        ) -> SimServiceClient<InterceptedService<T, F>>
        where
            F: tonic::service::Interceptor,
            T::ResponseBody: Default,
            T: tonic::codegen::Service<
                http::Request<tonic::body::Body>,
                Response = http::Response<
                    <T as tonic::client::GrpcService<tonic::body::Body>>::ResponseBody,
                >,
            >,
            <T as tonic::codegen::Service<
                http::Request<tonic::body::Body>,
            >>::Error: Into<StdError> + std::marker::Send + std::marker::Sync,
        {
            SimServiceClient::new(InterceptedService::new(inner, interceptor))
        }
        /// Compress requests with the given encoding.
        ///
        /// This requires the server to support it otherwise it might respond with an
        /// error.
        #[must_use]
        pub fn send_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.inner = self.inner.send_compressed(encoding);
            self
        }
        /// Enable decompressing responses.
        #[must_use]
        pub fn accept_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.inner = self.inner.accept_compressed(encoding);
            self
        }
        /// Limits the maximum size of a decoded message.
        ///
        /// Default: `4MB`
        #[must_use]
        pub fn max_decoding_message_size(mut self, limit: usize) -> Self {
            self.inner = self.inner.max_decoding_message_size(limit);
            self
        }
        /// Limits the maximum size of an encoded message.
        ///
        /// Default: `usize::MAX`
        #[must_use]
        pub fn max_encoding_message_size(mut self, limit: usize) -> Self {
            self.inner = self.inner.max_encoding_message_size(limit);
            self
        }
        ///
        pub async fn get_joint(
            &mut self,
            request: impl tonic::IntoRequest<super::GetJointRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetJointResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/GetJoint",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "GetJoint"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn move_joints(
            &mut self,
            request: impl tonic::IntoRequest<super::MoveJointsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::MoveJointsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/MoveJoints",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "MoveJoints"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn move_joints_and_wait(
            &mut self,
            request: impl tonic::IntoRequest<super::MoveJointsAndWaitRequest>,
        ) -> std::result::Result<
            tonic::Response<tonic::codec::Streaming<super::MoveJointsAndWaitResponse>>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/MoveJointsAndWait",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new("aemulus.sim.v1.SimService", "MoveJointsAndWait"),
                );
            self.inner.server_streaming(req, path, codec).await
        }
        ///
        pub async fn set_actuator(
            &mut self,
            request: impl tonic::IntoRequest<super::SetActuatorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SetActuatorResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/SetActuator",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "SetActuator"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn stream_state(
            &mut self,
            request: impl tonic::IntoRequest<super::StreamStateRequest>,
        ) -> std::result::Result<
            tonic::Response<tonic::codec::Streaming<super::StreamStateResponse>>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/StreamState",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "StreamState"));
            self.inner.server_streaming(req, path, codec).await
        }
        ///
        pub async fn stream_event(
            &mut self,
            request: impl tonic::IntoRequest<super::StreamEventRequest>,
        ) -> std::result::Result<
            tonic::Response<tonic::codec::Streaming<super::StreamEventResponse>>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/StreamEvent",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "StreamEvent"));
            self.inner.server_streaming(req, path, codec).await
        }
        ///
        pub async fn get_model(
            &mut self,
            request: impl tonic::IntoRequest<super::GetModelRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetModelResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/GetModel",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "GetModel"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn get_equality(
            &mut self,
            request: impl tonic::IntoRequest<super::GetEqualityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetEqualityResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/GetEquality",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "GetEquality"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn reset(
            &mut self,
            request: impl tonic::IntoRequest<super::ResetRequest>,
        ) -> std::result::Result<tonic::Response<super::ResetResponse>, tonic::Status> {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/Reset",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "Reset"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn get_time(
            &mut self,
            request: impl tonic::IntoRequest<super::GetTimeRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetTimeResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/GetTime",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "GetTime"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn set_speed(
            &mut self,
            request: impl tonic::IntoRequest<super::SetSpeedRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SetSpeedResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/SetSpeed",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "SetSpeed"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn get_sensor(
            &mut self,
            request: impl tonic::IntoRequest<super::GetSensorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSensorResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/GetSensor",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "GetSensor"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn add_model(
            &mut self,
            request: impl tonic::IntoRequest<super::AddModelRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AddModelResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/AddModel",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "AddModel"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn get_bodies(
            &mut self,
            request: impl tonic::IntoRequest<super::GetBodiesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetBodiesResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/GetBodies",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "GetBodies"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn set_body_pose(
            &mut self,
            request: impl tonic::IntoRequest<super::SetBodyPoseRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SetBodyPoseResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/SetBodyPose",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "SetBodyPose"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn set_equality(
            &mut self,
            request: impl tonic::IntoRequest<super::SetEqualityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SetEqualityResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/SetEquality",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "SetEquality"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn set_gravcomp(
            &mut self,
            request: impl tonic::IntoRequest<super::SetGravcompRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SetGravcompResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/SetGravcomp",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "SetGravcomp"));
            self.inner.unary(req, path, codec).await
        }
        ///
        pub async fn sweep(
            &mut self,
            request: impl tonic::IntoRequest<super::SweepRequest>,
        ) -> std::result::Result<tonic::Response<super::SweepResponse>, tonic::Status> {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/aemulus.sim.v1.SimService/Sweep",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("aemulus.sim.v1.SimService", "Sweep"));
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod sim_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with SimServiceServer.
    #[async_trait]
    pub trait SimService: std::marker::Send + std::marker::Sync + 'static {
        ///
        async fn get_joint(
            &self,
            request: tonic::Request<super::GetJointRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetJointResponse>,
            tonic::Status,
        >;
        ///
        async fn move_joints(
            &self,
            request: tonic::Request<super::MoveJointsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::MoveJointsResponse>,
            tonic::Status,
        >;
        /// Server streaming response type for the MoveJointsAndWait method.
        type MoveJointsAndWaitStream: tonic::codegen::tokio_stream::Stream<
                Item = std::result::Result<
                    super::MoveJointsAndWaitResponse,
                    tonic::Status,
                >,
            >
            + std::marker::Send
            + 'static;
        ///
        async fn move_joints_and_wait(
            &self,
            request: tonic::Request<super::MoveJointsAndWaitRequest>,
        ) -> std::result::Result<
            tonic::Response<Self::MoveJointsAndWaitStream>,
            tonic::Status,
        >;
        ///
        async fn set_actuator(
            &self,
            request: tonic::Request<super::SetActuatorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SetActuatorResponse>,
            tonic::Status,
        >;
        /// Server streaming response type for the StreamState method.
        type StreamStateStream: tonic::codegen::tokio_stream::Stream<
                Item = std::result::Result<super::StreamStateResponse, tonic::Status>,
            >
            + std::marker::Send
            + 'static;
        ///
        async fn stream_state(
            &self,
            request: tonic::Request<super::StreamStateRequest>,
        ) -> std::result::Result<
            tonic::Response<Self::StreamStateStream>,
            tonic::Status,
        >;
        /// Server streaming response type for the StreamEvent method.
        type StreamEventStream: tonic::codegen::tokio_stream::Stream<
                Item = std::result::Result<super::StreamEventResponse, tonic::Status>,
            >
            + std::marker::Send
            + 'static;
        ///
        async fn stream_event(
            &self,
            request: tonic::Request<super::StreamEventRequest>,
        ) -> std::result::Result<
            tonic::Response<Self::StreamEventStream>,
            tonic::Status,
        >;
        ///
        async fn get_model(
            &self,
            request: tonic::Request<super::GetModelRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetModelResponse>,
            tonic::Status,
        >;
        ///
        async fn get_equality(
            &self,
            request: tonic::Request<super::GetEqualityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetEqualityResponse>,
            tonic::Status,
        >;
        ///
        async fn reset(
            &self,
            request: tonic::Request<super::ResetRequest>,
        ) -> std::result::Result<tonic::Response<super::ResetResponse>, tonic::Status>;
        ///
        async fn get_time(
            &self,
            request: tonic::Request<super::GetTimeRequest>,
        ) -> std::result::Result<tonic::Response<super::GetTimeResponse>, tonic::Status>;
        ///
        async fn set_speed(
            &self,
            request: tonic::Request<super::SetSpeedRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SetSpeedResponse>,
            tonic::Status,
        >;
        ///
        async fn get_sensor(
            &self,
            request: tonic::Request<super::GetSensorRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetSensorResponse>,
            tonic::Status,
        >;
        ///
        async fn add_model(
            &self,
            request: tonic::Request<super::AddModelRequest>,
        ) -> std::result::Result<
            tonic::Response<super::AddModelResponse>,
            tonic::Status,
        >;
        ///
        async fn get_bodies(
            &self,
            request: tonic::Request<super::GetBodiesRequest>,
        ) -> std::result::Result<
            tonic::Response<super::GetBodiesResponse>,
            tonic::Status,
        >;
        ///
        async fn set_body_pose(
            &self,
            request: tonic::Request<super::SetBodyPoseRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SetBodyPoseResponse>,
            tonic::Status,
        >;
        ///
        async fn set_equality(
            &self,
            request: tonic::Request<super::SetEqualityRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SetEqualityResponse>,
            tonic::Status,
        >;
        ///
        async fn set_gravcomp(
            &self,
            request: tonic::Request<super::SetGravcompRequest>,
        ) -> std::result::Result<
            tonic::Response<super::SetGravcompResponse>,
            tonic::Status,
        >;
        ///
        async fn sweep(
            &self,
            request: tonic::Request<super::SweepRequest>,
        ) -> std::result::Result<tonic::Response<super::SweepResponse>, tonic::Status>;
    }
    ///
    #[derive(Debug)]
    pub struct SimServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> SimServiceServer<T> {
        pub fn new(inner: T) -> Self {
            Self::from_arc(Arc::new(inner))
        }
        pub fn from_arc(inner: Arc<T>) -> Self {
            Self {
                inner,
                accept_compression_encodings: Default::default(),
                send_compression_encodings: Default::default(),
                max_decoding_message_size: None,
                max_encoding_message_size: None,
            }
        }
        pub fn with_interceptor<F>(
            inner: T,
            interceptor: F,
        ) -> InterceptedService<Self, F>
        where
            F: tonic::service::Interceptor,
        {
            InterceptedService::new(Self::new(inner), interceptor)
        }
        /// Enable decompressing requests with the given encoding.
        #[must_use]
        pub fn accept_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.accept_compression_encodings.enable(encoding);
            self
        }
        /// Compress responses with the given encoding, if the client supports it.
        #[must_use]
        pub fn send_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.send_compression_encodings.enable(encoding);
            self
        }
        /// Limits the maximum size of a decoded message.
        ///
        /// Default: `4MB`
        #[must_use]
        pub fn max_decoding_message_size(mut self, limit: usize) -> Self {
            self.max_decoding_message_size = Some(limit);
            self
        }
        /// Limits the maximum size of an encoded message.
        ///
        /// Default: `usize::MAX`
        #[must_use]
        pub fn max_encoding_message_size(mut self, limit: usize) -> Self {
            self.max_encoding_message_size = Some(limit);
            self
        }
    }
    impl<T, B> tonic::codegen::Service<http::Request<B>> for SimServiceServer<T>
    where
        T: SimService,
        B: Body + std::marker::Send + 'static,
        B::Error: Into<StdError> + std::marker::Send + 'static,
    {
        type Response = http::Response<tonic::body::Body>;
        type Error = std::convert::Infallible;
        type Future = BoxFuture<Self::Response, Self::Error>;
        fn poll_ready(
            &mut self,
            _cx: &mut Context<'_>,
        ) -> Poll<std::result::Result<(), Self::Error>> {
            Poll::Ready(Ok(()))
        }
        fn call(&mut self, req: http::Request<B>) -> Self::Future {
            match req.uri().path() {
                "/aemulus.sim.v1.SimService/GetJoint" => {
                    #[allow(non_camel_case_types)]
                    struct GetJointSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::GetJointRequest>
                    for GetJointSvc<T> {
                        type Response = super::GetJointResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetJointRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::get_joint(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetJointSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/MoveJoints" => {
                    #[allow(non_camel_case_types)]
                    struct MoveJointsSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::MoveJointsRequest>
                    for MoveJointsSvc<T> {
                        type Response = super::MoveJointsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::MoveJointsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::move_joints(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = MoveJointsSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/MoveJointsAndWait" => {
                    #[allow(non_camel_case_types)]
                    struct MoveJointsAndWaitSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::ServerStreamingService<
                        super::MoveJointsAndWaitRequest,
                    > for MoveJointsAndWaitSvc<T> {
                        type Response = super::MoveJointsAndWaitResponse;
                        type ResponseStream = T::MoveJointsAndWaitStream;
                        type Future = BoxFuture<
                            tonic::Response<Self::ResponseStream>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::MoveJointsAndWaitRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::move_joints_and_wait(&inner, request)
                                    .await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = MoveJointsAndWaitSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.server_streaming(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/SetActuator" => {
                    #[allow(non_camel_case_types)]
                    struct SetActuatorSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::SetActuatorRequest>
                    for SetActuatorSvc<T> {
                        type Response = super::SetActuatorResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SetActuatorRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::set_actuator(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = SetActuatorSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/StreamState" => {
                    #[allow(non_camel_case_types)]
                    struct StreamStateSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::ServerStreamingService<super::StreamStateRequest>
                    for StreamStateSvc<T> {
                        type Response = super::StreamStateResponse;
                        type ResponseStream = T::StreamStateStream;
                        type Future = BoxFuture<
                            tonic::Response<Self::ResponseStream>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::StreamStateRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::stream_state(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = StreamStateSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.server_streaming(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/StreamEvent" => {
                    #[allow(non_camel_case_types)]
                    struct StreamEventSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::ServerStreamingService<super::StreamEventRequest>
                    for StreamEventSvc<T> {
                        type Response = super::StreamEventResponse;
                        type ResponseStream = T::StreamEventStream;
                        type Future = BoxFuture<
                            tonic::Response<Self::ResponseStream>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::StreamEventRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::stream_event(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = StreamEventSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.server_streaming(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/GetModel" => {
                    #[allow(non_camel_case_types)]
                    struct GetModelSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::GetModelRequest>
                    for GetModelSvc<T> {
                        type Response = super::GetModelResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetModelRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::get_model(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetModelSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/GetEquality" => {
                    #[allow(non_camel_case_types)]
                    struct GetEqualitySvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::GetEqualityRequest>
                    for GetEqualitySvc<T> {
                        type Response = super::GetEqualityResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetEqualityRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::get_equality(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetEqualitySvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/Reset" => {
                    #[allow(non_camel_case_types)]
                    struct ResetSvc<T: SimService>(pub Arc<T>);
                    impl<T: SimService> tonic::server::UnaryService<super::ResetRequest>
                    for ResetSvc<T> {
                        type Response = super::ResetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ResetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::reset(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ResetSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/GetTime" => {
                    #[allow(non_camel_case_types)]
                    struct GetTimeSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::GetTimeRequest>
                    for GetTimeSvc<T> {
                        type Response = super::GetTimeResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetTimeRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::get_time(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetTimeSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/SetSpeed" => {
                    #[allow(non_camel_case_types)]
                    struct SetSpeedSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::SetSpeedRequest>
                    for SetSpeedSvc<T> {
                        type Response = super::SetSpeedResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SetSpeedRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::set_speed(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = SetSpeedSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/GetSensor" => {
                    #[allow(non_camel_case_types)]
                    struct GetSensorSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::GetSensorRequest>
                    for GetSensorSvc<T> {
                        type Response = super::GetSensorResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetSensorRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::get_sensor(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetSensorSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/AddModel" => {
                    #[allow(non_camel_case_types)]
                    struct AddModelSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::AddModelRequest>
                    for AddModelSvc<T> {
                        type Response = super::AddModelResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::AddModelRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::add_model(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = AddModelSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/GetBodies" => {
                    #[allow(non_camel_case_types)]
                    struct GetBodiesSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::GetBodiesRequest>
                    for GetBodiesSvc<T> {
                        type Response = super::GetBodiesResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetBodiesRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::get_bodies(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = GetBodiesSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/SetBodyPose" => {
                    #[allow(non_camel_case_types)]
                    struct SetBodyPoseSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::SetBodyPoseRequest>
                    for SetBodyPoseSvc<T> {
                        type Response = super::SetBodyPoseResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SetBodyPoseRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::set_body_pose(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = SetBodyPoseSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/SetEquality" => {
                    #[allow(non_camel_case_types)]
                    struct SetEqualitySvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::SetEqualityRequest>
                    for SetEqualitySvc<T> {
                        type Response = super::SetEqualityResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SetEqualityRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::set_equality(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = SetEqualitySvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/SetGravcomp" => {
                    #[allow(non_camel_case_types)]
                    struct SetGravcompSvc<T: SimService>(pub Arc<T>);
                    impl<
                        T: SimService,
                    > tonic::server::UnaryService<super::SetGravcompRequest>
                    for SetGravcompSvc<T> {
                        type Response = super::SetGravcompResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SetGravcompRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::set_gravcomp(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = SetGravcompSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/aemulus.sim.v1.SimService/Sweep" => {
                    #[allow(non_camel_case_types)]
                    struct SweepSvc<T: SimService>(pub Arc<T>);
                    impl<T: SimService> tonic::server::UnaryService<super::SweepRequest>
                    for SweepSvc<T> {
                        type Response = super::SweepResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SweepRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SimService>::sweep(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = SweepSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                _ => {
                    Box::pin(async move {
                        let mut response = http::Response::new(
                            tonic::body::Body::default(),
                        );
                        let headers = response.headers_mut();
                        headers
                            .insert(
                                tonic::Status::GRPC_STATUS,
                                (tonic::Code::Unimplemented as i32).into(),
                            );
                        headers
                            .insert(
                                http::header::CONTENT_TYPE,
                                tonic::metadata::GRPC_CONTENT_TYPE,
                            );
                        Ok(response)
                    })
                }
            }
        }
    }
    impl<T> Clone for SimServiceServer<T> {
        fn clone(&self) -> Self {
            let inner = self.inner.clone();
            Self {
                inner,
                accept_compression_encodings: self.accept_compression_encodings,
                send_compression_encodings: self.send_compression_encodings,
                max_decoding_message_size: self.max_decoding_message_size,
                max_encoding_message_size: self.max_encoding_message_size,
            }
        }
    }
    /// Generated gRPC service name
    pub const SERVICE_NAME: &str = "aemulus.sim.v1.SimService";
    impl<T> tonic::server::NamedService for SimServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
