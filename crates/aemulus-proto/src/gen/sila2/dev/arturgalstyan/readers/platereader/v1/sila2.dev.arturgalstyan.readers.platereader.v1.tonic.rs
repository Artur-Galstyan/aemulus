// @generated
/// Generated client implementations.
pub mod plate_reader_client {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    use tonic::codegen::http::Uri;
    /// Controls a device that takes a microplate on a drawer, reads it, and gives it back on the drawer. For example a flow cytometer with a plate loader, or a plate reader.
    #[derive(Debug, Clone)]
    pub struct PlateReaderClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl PlateReaderClient<tonic::transport::Channel> {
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
    impl<T> PlateReaderClient<T>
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
        ) -> PlateReaderClient<InterceptedService<T, F>>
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
            PlateReaderClient::new(InterceptedService::new(inner, interceptor))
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
        /// Moves the drawer out and returns when it is open. Then a plate can be put on the drawer or taken from it.
        pub async fn open_drawer(
            &mut self,
            request: impl tonic::IntoRequest<super::OpenDrawerParameters>,
        ) -> std::result::Result<
            tonic::Response<super::OpenDrawerResponses>,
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/OpenDrawer",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader",
                        "OpenDrawer",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        /// Moves the drawer in and returns when it is closed.
        pub async fn close_drawer(
            &mut self,
            request: impl tonic::IntoRequest<super::CloseDrawerParameters>,
        ) -> std::result::Result<
            tonic::Response<super::CloseDrawerResponses>,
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/CloseDrawer",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader",
                        "CloseDrawer",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        /// Reads the plate on the closed drawer for the given duration. The drawer must be closed.
        pub async fn read(
            &mut self,
            request: impl tonic::IntoRequest<super::ReadParameters>,
        ) -> std::result::Result<
            tonic::Response<
                super::super::super::super::super::super::org::silastandard::CommandConfirmation,
            >,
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/Read",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader",
                        "Read",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        /// Monitor the state of Read
        pub async fn read_info(
            &mut self,
            request: impl tonic::IntoRequest<
                super::super::super::super::super::super::org::silastandard::CommandExecutionUuid,
            >,
        ) -> std::result::Result<
            tonic::Response<
                tonic::codec::Streaming<
                    super::super::super::super::super::super::org::silastandard::ExecutionInfo,
                >,
            >,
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/Read_Info",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader",
                        "Read_Info",
                    ),
                );
            self.inner.server_streaming(req, path, codec).await
        }
        /// Retrieve result of Read
        pub async fn read_result(
            &mut self,
            request: impl tonic::IntoRequest<
                super::super::super::super::super::super::org::silastandard::CommandExecutionUuid,
            >,
        ) -> std::result::Result<tonic::Response<super::ReadResponses>, tonic::Status> {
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/Read_Result",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader",
                        "Read_Result",
                    ),
                );
            self.inner.unary(req, path, codec).await
        }
        /// True when the drawer is open.
        pub async fn subscribe_drawer_open(
            &mut self,
            request: impl tonic::IntoRequest<super::SubscribeDrawerOpenParameters>,
        ) -> std::result::Result<
            tonic::Response<
                tonic::codec::Streaming<super::SubscribeDrawerOpenResponses>,
            >,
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/Subscribe_DrawerOpen",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(
                    GrpcMethod::new(
                        "sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader",
                        "Subscribe_DrawerOpen",
                    ),
                );
            self.inner.server_streaming(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod plate_reader_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with PlateReaderServer.
    #[async_trait]
    pub trait PlateReader: std::marker::Send + std::marker::Sync + 'static {
        /// Moves the drawer out and returns when it is open. Then a plate can be put on the drawer or taken from it.
        async fn open_drawer(
            &self,
            request: tonic::Request<super::OpenDrawerParameters>,
        ) -> std::result::Result<
            tonic::Response<super::OpenDrawerResponses>,
            tonic::Status,
        >;
        /// Moves the drawer in and returns when it is closed.
        async fn close_drawer(
            &self,
            request: tonic::Request<super::CloseDrawerParameters>,
        ) -> std::result::Result<
            tonic::Response<super::CloseDrawerResponses>,
            tonic::Status,
        >;
        /// Reads the plate on the closed drawer for the given duration. The drawer must be closed.
        async fn read(
            &self,
            request: tonic::Request<super::ReadParameters>,
        ) -> std::result::Result<
            tonic::Response<
                super::super::super::super::super::super::org::silastandard::CommandConfirmation,
            >,
            tonic::Status,
        >;
        /// Server streaming response type for the Read_Info method.
        type Read_InfoStream: tonic::codegen::tokio_stream::Stream<
                Item = std::result::Result<
                    super::super::super::super::super::super::org::silastandard::ExecutionInfo,
                    tonic::Status,
                >,
            >
            + std::marker::Send
            + 'static;
        /// Monitor the state of Read
        async fn read_info(
            &self,
            request: tonic::Request<
                super::super::super::super::super::super::org::silastandard::CommandExecutionUuid,
            >,
        ) -> std::result::Result<tonic::Response<Self::Read_InfoStream>, tonic::Status>;
        /// Retrieve result of Read
        async fn read_result(
            &self,
            request: tonic::Request<
                super::super::super::super::super::super::org::silastandard::CommandExecutionUuid,
            >,
        ) -> std::result::Result<tonic::Response<super::ReadResponses>, tonic::Status>;
        /// Server streaming response type for the Subscribe_DrawerOpen method.
        type Subscribe_DrawerOpenStream: tonic::codegen::tokio_stream::Stream<
                Item = std::result::Result<
                    super::SubscribeDrawerOpenResponses,
                    tonic::Status,
                >,
            >
            + std::marker::Send
            + 'static;
        /// True when the drawer is open.
        async fn subscribe_drawer_open(
            &self,
            request: tonic::Request<super::SubscribeDrawerOpenParameters>,
        ) -> std::result::Result<
            tonic::Response<Self::Subscribe_DrawerOpenStream>,
            tonic::Status,
        >;
    }
    /// Controls a device that takes a microplate on a drawer, reads it, and gives it back on the drawer. For example a flow cytometer with a plate loader, or a plate reader.
    #[derive(Debug)]
    pub struct PlateReaderServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> PlateReaderServer<T> {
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
    impl<T, B> tonic::codegen::Service<http::Request<B>> for PlateReaderServer<T>
    where
        T: PlateReader,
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/OpenDrawer" => {
                    #[allow(non_camel_case_types)]
                    struct OpenDrawerSvc<T: PlateReader>(pub Arc<T>);
                    impl<
                        T: PlateReader,
                    > tonic::server::UnaryService<super::OpenDrawerParameters>
                    for OpenDrawerSvc<T> {
                        type Response = super::OpenDrawerResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::OpenDrawerParameters>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PlateReader>::open_drawer(&inner, request).await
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
                        let method = OpenDrawerSvc(inner);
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/CloseDrawer" => {
                    #[allow(non_camel_case_types)]
                    struct CloseDrawerSvc<T: PlateReader>(pub Arc<T>);
                    impl<
                        T: PlateReader,
                    > tonic::server::UnaryService<super::CloseDrawerParameters>
                    for CloseDrawerSvc<T> {
                        type Response = super::CloseDrawerResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::CloseDrawerParameters>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PlateReader>::close_drawer(&inner, request).await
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
                        let method = CloseDrawerSvc(inner);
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/Read" => {
                    #[allow(non_camel_case_types)]
                    struct ReadSvc<T: PlateReader>(pub Arc<T>);
                    impl<
                        T: PlateReader,
                    > tonic::server::UnaryService<super::ReadParameters> for ReadSvc<T> {
                        type Response = super::super::super::super::super::super::org::silastandard::CommandConfirmation;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ReadParameters>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PlateReader>::read(&inner, request).await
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
                        let method = ReadSvc(inner);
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/Read_Info" => {
                    #[allow(non_camel_case_types)]
                    struct Read_InfoSvc<T: PlateReader>(pub Arc<T>);
                    impl<
                        T: PlateReader,
                    > tonic::server::ServerStreamingService<
                        super::super::super::super::super::super::org::silastandard::CommandExecutionUuid,
                    > for Read_InfoSvc<T> {
                        type Response = super::super::super::super::super::super::org::silastandard::ExecutionInfo;
                        type ResponseStream = T::Read_InfoStream;
                        type Future = BoxFuture<
                            tonic::Response<Self::ResponseStream>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::super::super::super::super::super::org::silastandard::CommandExecutionUuid,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PlateReader>::read_info(&inner, request).await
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
                        let method = Read_InfoSvc(inner);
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/Read_Result" => {
                    #[allow(non_camel_case_types)]
                    struct Read_ResultSvc<T: PlateReader>(pub Arc<T>);
                    impl<
                        T: PlateReader,
                    > tonic::server::UnaryService<
                        super::super::super::super::super::super::org::silastandard::CommandExecutionUuid,
                    > for Read_ResultSvc<T> {
                        type Response = super::ReadResponses;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<
                                super::super::super::super::super::super::org::silastandard::CommandExecutionUuid,
                            >,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PlateReader>::read_result(&inner, request).await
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
                        let method = Read_ResultSvc(inner);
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
                "/sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader/Subscribe_DrawerOpen" => {
                    #[allow(non_camel_case_types)]
                    struct Subscribe_DrawerOpenSvc<T: PlateReader>(pub Arc<T>);
                    impl<
                        T: PlateReader,
                    > tonic::server::ServerStreamingService<
                        super::SubscribeDrawerOpenParameters,
                    > for Subscribe_DrawerOpenSvc<T> {
                        type Response = super::SubscribeDrawerOpenResponses;
                        type ResponseStream = T::Subscribe_DrawerOpenStream;
                        type Future = BoxFuture<
                            tonic::Response<Self::ResponseStream>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::SubscribeDrawerOpenParameters>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PlateReader>::subscribe_drawer_open(&inner, request)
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
                        let method = Subscribe_DrawerOpenSvc(inner);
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
    impl<T> Clone for PlateReaderServer<T> {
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
    pub const SERVICE_NAME: &str = "sila2.dev.arturgalstyan.readers.platereader.v1.PlateReader";
    impl<T> tonic::server::NamedService for PlateReaderServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
