// @generated
/// Generated client implementations.
pub mod si_la_service_client {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    use tonic::codegen::http::Uri;
    #[derive(Debug, Clone)]
    pub struct SiLaServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl SiLaServiceClient<tonic::transport::Channel> {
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
    impl<T> SiLaServiceClient<T>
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
        ) -> SiLaServiceClient<InterceptedService<T, F>>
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
            SiLaServiceClient::new(InterceptedService::new(inner, interceptor))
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
        pub async fn get_feature_definition(
            &mut self,
            request: impl tonic::IntoRequest<super::GetFeatureDefinitionParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetFeatureDefinitionResponses>,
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/GetFeatureDefinition",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.org.silastandard.core.silaservice.v1.SiLAService",
                        "GetFeatureDefinition",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn set_server_name(
            &mut self,
            request: impl tonic::IntoRequest<super::SetServerNameParameters>,
        ) -> std::result::Result<
            tonic::Response<super::SetServerNameResponses>,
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/SetServerName",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.org.silastandard.core.silaservice.v1.SiLAService",
                        "SetServerName",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_server_name(
            &mut self,
            request: impl tonic::IntoRequest<super::GetServerNameParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerNameResponses>,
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerName",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.org.silastandard.core.silaservice.v1.SiLAService",
                        "Get_ServerName",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_server_type(
            &mut self,
            request: impl tonic::IntoRequest<super::GetServerTypeParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerTypeResponses>,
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerType",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.org.silastandard.core.silaservice.v1.SiLAService",
                        "Get_ServerType",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_server_uuid(
            &mut self,
            request: impl tonic::IntoRequest<super::GetServerUuidParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerUuidResponses>,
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerUUID",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.org.silastandard.core.silaservice.v1.SiLAService",
                        "Get_ServerUUID",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_server_description(
            &mut self,
            request: impl tonic::IntoRequest<super::GetServerDescriptionParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerDescriptionResponses>,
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerDescription",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.org.silastandard.core.silaservice.v1.SiLAService",
                        "Get_ServerDescription",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_server_version(
            &mut self,
            request: impl tonic::IntoRequest<super::GetServerVersionParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerVersionResponses>,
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerVersion",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.org.silastandard.core.silaservice.v1.SiLAService",
                        "Get_ServerVersion",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_server_vendor_url(
            &mut self,
            request: impl tonic::IntoRequest<super::GetServerVendorUrlParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerVendorUrlResponses>,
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerVendorURL",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.org.silastandard.core.silaservice.v1.SiLAService",
                        "Get_ServerVendorURL",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        pub async fn get_implemented_features(
            &mut self,
            request: impl tonic::IntoRequest<super::GetImplementedFeaturesParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetImplementedFeaturesResponses>,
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ImplementedFeatures",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.org.silastandard.core.silaservice.v1.SiLAService",
                        "Get_ImplementedFeatures",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod si_la_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with SiLaServiceServer.
    #[async_trait]
    pub trait SiLaService: std::marker::Send + std::marker::Sync + 'static {
        async fn get_feature_definition(
            &self,
            request: tonic::Request<super::GetFeatureDefinitionParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetFeatureDefinitionResponses>,
            tonic::Status,
        >;
        async fn set_server_name(
            &self,
            request: tonic::Request<super::SetServerNameParameters>,
        ) -> std::result::Result<
            tonic::Response<super::SetServerNameResponses>,
            tonic::Status,
        >;
        async fn get_server_name(
            &self,
            request: tonic::Request<super::GetServerNameParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerNameResponses>,
            tonic::Status,
        >;
        async fn get_server_type(
            &self,
            request: tonic::Request<super::GetServerTypeParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerTypeResponses>,
            tonic::Status,
        >;
        async fn get_server_uuid(
            &self,
            request: tonic::Request<super::GetServerUuidParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerUuidResponses>,
            tonic::Status,
        >;
        async fn get_server_description(
            &self,
            request: tonic::Request<super::GetServerDescriptionParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerDescriptionResponses>,
            tonic::Status,
        >;
        async fn get_server_version(
            &self,
            request: tonic::Request<super::GetServerVersionParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerVersionResponses>,
            tonic::Status,
        >;
        async fn get_server_vendor_url(
            &self,
            request: tonic::Request<super::GetServerVendorUrlParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetServerVendorUrlResponses>,
            tonic::Status,
        >;
        async fn get_implemented_features(
            &self,
            request: tonic::Request<super::GetImplementedFeaturesParameters>,
        ) -> std::result::Result<
            tonic::Response<super::GetImplementedFeaturesResponses>,
            tonic::Status,
        >;
    }
    #[derive(Debug)]
    pub struct SiLaServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> SiLaServiceServer<T> {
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
    impl<T, B> tonic::codegen::Service<http::Request<B>> for SiLaServiceServer<T>
    where
        T: SiLaService,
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/GetFeatureDefinition" => {
                    #[allow(non_camel_case_types)]
                    struct GetFeatureDefinitionSvc<T: SiLaService>(pub Arc<T>);
                    impl<
                        T: SiLaService,
                    > tonic::server::UnaryService<super::GetFeatureDefinitionParameters>
                    for GetFeatureDefinitionSvc<T> {
                        type Response = super::GetFeatureDefinitionResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetFeatureDefinitionParameters,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SiLaService>::get_feature_definition(&inner, request)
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
                        let method = GetFeatureDefinitionSvc(inner);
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/SetServerName" => {
                    #[allow(non_camel_case_types)]
                    struct SetServerNameSvc<T: SiLaService>(pub Arc<T>);
                    impl<
                        T: SiLaService,
                    > tonic::server::UnaryService<super::SetServerNameParameters>
                    for SetServerNameSvc<T> {
                        type Response = super::SetServerNameResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SetServerNameParameters>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SiLaService>::set_server_name(&inner, request).await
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
                        let method = SetServerNameSvc(inner);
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerName" => {
                    #[allow(non_camel_case_types)]
                    struct Get_ServerNameSvc<T: SiLaService>(pub Arc<T>);
                    impl<
                        T: SiLaService,
                    > tonic::server::UnaryService<super::GetServerNameParameters>
                    for Get_ServerNameSvc<T> {
                        type Response = super::GetServerNameResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetServerNameParameters>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SiLaService>::get_server_name(&inner, request).await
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
                        let method = Get_ServerNameSvc(inner);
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerType" => {
                    #[allow(non_camel_case_types)]
                    struct Get_ServerTypeSvc<T: SiLaService>(pub Arc<T>);
                    impl<
                        T: SiLaService,
                    > tonic::server::UnaryService<super::GetServerTypeParameters>
                    for Get_ServerTypeSvc<T> {
                        type Response = super::GetServerTypeResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetServerTypeParameters>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SiLaService>::get_server_type(&inner, request).await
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
                        let method = Get_ServerTypeSvc(inner);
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerUUID" => {
                    #[allow(non_camel_case_types)]
                    struct Get_ServerUUIDSvc<T: SiLaService>(pub Arc<T>);
                    impl<
                        T: SiLaService,
                    > tonic::server::UnaryService<super::GetServerUuidParameters>
                    for Get_ServerUUIDSvc<T> {
                        type Response = super::GetServerUuidResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetServerUuidParameters>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SiLaService>::get_server_uuid(&inner, request).await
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
                        let method = Get_ServerUUIDSvc(inner);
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerDescription" => {
                    #[allow(non_camel_case_types)]
                    struct Get_ServerDescriptionSvc<T: SiLaService>(pub Arc<T>);
                    impl<
                        T: SiLaService,
                    > tonic::server::UnaryService<super::GetServerDescriptionParameters>
                    for Get_ServerDescriptionSvc<T> {
                        type Response = super::GetServerDescriptionResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetServerDescriptionParameters,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SiLaService>::get_server_description(&inner, request)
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
                        let method = Get_ServerDescriptionSvc(inner);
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerVersion" => {
                    #[allow(non_camel_case_types)]
                    struct Get_ServerVersionSvc<T: SiLaService>(pub Arc<T>);
                    impl<
                        T: SiLaService,
                    > tonic::server::UnaryService<super::GetServerVersionParameters>
                    for Get_ServerVersionSvc<T> {
                        type Response = super::GetServerVersionResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetServerVersionParameters>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SiLaService>::get_server_version(&inner, request)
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
                        let method = Get_ServerVersionSvc(inner);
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ServerVendorURL" => {
                    #[allow(non_camel_case_types)]
                    struct Get_ServerVendorURLSvc<T: SiLaService>(pub Arc<T>);
                    impl<
                        T: SiLaService,
                    > tonic::server::UnaryService<super::GetServerVendorUrlParameters>
                    for Get_ServerVendorURLSvc<T> {
                        type Response = super::GetServerVendorUrlResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::GetServerVendorUrlParameters>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SiLaService>::get_server_vendor_url(&inner, request)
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
                        let method = Get_ServerVendorURLSvc(inner);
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
                "/sila2.org.silastandard.core.silaservice.v1.SiLAService/Get_ImplementedFeatures" => {
                    #[allow(non_camel_case_types)]
                    struct Get_ImplementedFeaturesSvc<T: SiLaService>(pub Arc<T>);
                    impl<
                        T: SiLaService,
                    > tonic::server::UnaryService<
                        super::GetImplementedFeaturesParameters,
                    > for Get_ImplementedFeaturesSvc<T> {
                        type Response = super::GetImplementedFeaturesResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::GetImplementedFeaturesParameters,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as SiLaService>::get_implemented_features(
                                        &inner,
                                        request,
                                    )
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
                        let method = Get_ImplementedFeaturesSvc(inner);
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
    impl<T> Clone for SiLaServiceServer<T> {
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
    pub const SERVICE_NAME: &str = "sila2.org.silastandard.core.silaservice.v1.SiLAService";
    impl<T> tonic::server::NamedService for SiLaServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
