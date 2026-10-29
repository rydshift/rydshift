// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlSession {
    /// `Foundation.URLSession.bytes(from:delegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "bytes(from:delegate:)", throws, async)
    )]
    pub fn bytes_from_delegate(
        &self,
        url: &Url,
        delegate: Option<&AnyUrlSessionTaskDelegate>,
    ) -> Pending<Result<(UrlSessionAsyncBytes, UrlResponse), Error>> {
        let _ = (url, delegate);
        match self.absent {}
    }

    /// `Foundation.URLSession.data(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(for:)", throws, async))]
    pub fn data_for(&self, request: &UrlRequest) -> Pending<Result<(Vec<u8>, UrlResponse), Error>> {
        let _ = request;
        match self.absent {}
    }

    /// `Foundation.URLSession.data(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(from:)", throws, async))]
    pub fn data_from(&self, url: &Url) -> Pending<Result<(Vec<u8>, UrlResponse), Error>> {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.URLSession.upload(for:fromFile:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "upload(for:fromFile:)", throws, async)
    )]
    pub fn upload_for_from_file(
        &self,
        request: &UrlRequest,
        file_url: &Url,
    ) -> Pending<Result<(Vec<u8>, UrlResponse), Error>> {
        let _ = (request, file_url);
        match self.absent {}
    }

    /// `Foundation.URLSession.upload(for:from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "upload(for:from:)", throws, async)
    )]
    pub fn upload_for_from(
        &self,
        request: &UrlRequest,
        body_data: &[u8],
    ) -> Pending<Result<(Vec<u8>, UrlResponse), Error>> {
        let _ = (request, body_data);
        match self.absent {}
    }

    /// `Foundation.URLSession.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> UrlSession {
        platform.never()
    }

    /// `Foundation.URLSession.init(configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(configuration:)"))]
    pub fn with_configuration(
        platform: Platform,
        configuration: &UrlSessionConfiguration,
    ) -> UrlSession {
        let _ = configuration;
        platform.never()
    }

    /// `Foundation.URLSession.init(configuration:delegate:delegateQueue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(configuration:delegate:delegateQueue:)")
    )]
    pub fn with_configuration_delegate_delegate_queue(
        platform: Platform,
        configuration: &UrlSessionConfiguration,
        delegate: Option<&AnyUrlSessionDelegate>,
        queue: Option<&OperationQueue>,
    ) -> UrlSession {
        let _ = (configuration, delegate, queue);
        platform.never()
    }

    /// `Foundation.URLSession.delegateQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegateQueue"))]
    pub fn delegate_queue(&self) -> OperationQueue {
        match self.absent {}
    }

    /// `Foundation.URLSession.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUrlSessionDelegate> {
        match self.absent {}
    }
}

impl UrlSession {
    /// `Foundation.URLSession.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> UrlSessionConfiguration {
        match self.absent {}
    }

    /// `Foundation.URLSession.sessionDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sessionDescription"))]
    pub fn session_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLSession.sessionDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sessionDescription", set))]
    pub fn set_session_description(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSession.finishTasksAndInvalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "finishTasksAndInvalidate()"))]
    pub fn finish_tasks_and_invalidate(&self) {
        match self.absent {}
    }

    /// `Foundation.URLSession.invalidateAndCancel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateAndCancel()"))]
    pub fn invalidate_and_cancel(&self) {
        match self.absent {}
    }

    /// `Foundation.URLSession.reset(completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reset(completionHandler:)", callback = "hopped")
    )]
    pub fn reset(&self, completion_handler: Box<dyn FnMut()>) {
        let _ = completion_handler;
        match self.absent {}
    }

    /// `Foundation.URLSession.flush(completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "flush(completionHandler:)", callback = "hopped")
    )]
    pub fn flush(&self, completion_handler: Box<dyn FnMut()>) {
        let _ = completion_handler;
        match self.absent {}
    }

    /// `Foundation.URLSession.dataTask(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dataTask(with:)"))]
    pub fn data_task_with_url_request(&self, request: &UrlRequest) -> UrlSessionDataTask {
        let _ = request;
        match self.absent {}
    }

    /// `Foundation.URLSession.dataTask(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dataTask(with:)"))]
    pub fn data_task_with_url(&self, url: &Url) -> UrlSessionDataTask {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.URLSession.uploadTask(with:fromFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "uploadTask(with:fromFile:)"))]
    pub fn upload_task_with_from_file(
        &self,
        request: &UrlRequest,
        file_url: &Url,
    ) -> UrlSessionUploadTask {
        let _ = (request, file_url);
        match self.absent {}
    }
}
