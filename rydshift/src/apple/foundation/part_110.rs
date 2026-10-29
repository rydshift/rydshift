// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlSession {
    /// `Foundation.URLSession.uploadTask(with:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "uploadTask(with:from:)"))]
    pub fn upload_task_with_from(
        &self,
        request: &UrlRequest,
        body_data: &[u8],
    ) -> UrlSessionUploadTask {
        let _ = (request, body_data);
        match self.absent {}
    }

    /// `Foundation.URLSession.uploadTask(withResumeData:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "uploadTask(withResumeData:)"))]
    pub fn upload_task_with_resume_data(&self, resume_data: &[u8]) -> UrlSessionUploadTask {
        let _ = resume_data;
        match self.absent {}
    }

    /// `Foundation.URLSession.uploadTask(withStreamedRequest:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "uploadTask(withStreamedRequest:)")
    )]
    pub fn upload_task_with_streamed_request(&self, request: &UrlRequest) -> UrlSessionUploadTask {
        let _ = request;
        match self.absent {}
    }

    /// `Foundation.URLSession.downloadTask(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "downloadTask(with:)"))]
    pub fn download_task_with_url_request(&self, request: &UrlRequest) -> UrlSessionDownloadTask {
        let _ = request;
        match self.absent {}
    }

    /// `Foundation.URLSession.downloadTask(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "downloadTask(with:)"))]
    pub fn download_task_with_url(&self, url: &Url) -> UrlSessionDownloadTask {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.URLSession.downloadTask(withResumeData:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "downloadTask(withResumeData:)")
    )]
    pub fn download_task_with_resume_data(&self, resume_data: &[u8]) -> UrlSessionDownloadTask {
        let _ = resume_data;
        match self.absent {}
    }

    /// `Foundation.URLSession.streamTask(withHostName:port:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "streamTask(withHostName:port:)")
    )]
    pub fn stream_task(&self, hostname: &str, port: isize) -> UrlSessionStreamTask {
        let _ = (hostname, port);
        match self.absent {}
    }

    /// `Foundation.URLSession.webSocketTask(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "webSocketTask(with:)"))]
    pub fn web_socket_task_with_url(&self, url: &Url) -> UrlSessionWebSocketTask {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.URLSession.webSocketTask(with:protocols:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "webSocketTask(with:protocols:)")
    )]
    pub fn web_socket_task_with_protocols(
        &self,
        url: &Url,
        protocols: &[&str],
    ) -> UrlSessionWebSocketTask {
        let _ = (url, protocols);
        match self.absent {}
    }

    /// `Foundation.URLSession.webSocketTask(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "webSocketTask(with:)"))]
    pub fn web_socket_task_with_url_request(
        &self,
        request: &UrlRequest,
    ) -> UrlSessionWebSocketTask {
        let _ = request;
        match self.absent {}
    }
}

/// `Foundation.URLSession.AsyncBytes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLSession.AsyncBytes")
)]
pub struct UrlSessionAsyncBytes {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionAsyncBytes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionAsyncBytes {
    /// `Foundation.URLSession.AsyncBytes.task`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "task"))]
    pub fn task(&self) -> UrlSessionDataTask {
        match self.absent {}
    }
}

/// `Foundation.URLSessionConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionConfiguration")
)]
pub struct UrlSessionConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLSessionConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionConfiguration {
    /// `Foundation.URLSessionConfiguration.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> UrlSessionConfiguration {
        platform.never()
    }

    /// `Foundation.URLSessionConfiguration.ephemeral`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ephemeral"))]
    pub fn ephemeral(platform: Platform) -> UrlSessionConfiguration {
        platform.never()
    }

    /// `Foundation.URLSessionConfiguration.background(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "background(withIdentifier:)")
    )]
    pub fn background(platform: Platform, identifier: &str) -> UrlSessionConfiguration {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.URLSessionConfiguration.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.requestCachePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requestCachePolicy"))]
    pub fn request_cache_policy(&self) -> NsurlRequestCachePolicy {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.requestCachePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requestCachePolicy", set))]
    pub fn set_request_cache_policy(&self, value: NsurlRequestCachePolicy) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.timeoutIntervalForRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeoutIntervalForRequest"))]
    pub fn timeout_interval_for_request(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.timeoutIntervalForRequest`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "timeoutIntervalForRequest", set)
    )]
    pub fn set_timeout_interval_for_request(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.timeoutIntervalForResource`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "timeoutIntervalForResource")
    )]
    pub fn timeout_interval_for_resource(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.timeoutIntervalForResource`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "timeoutIntervalForResource", set)
    )]
    pub fn set_timeout_interval_for_resource(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
