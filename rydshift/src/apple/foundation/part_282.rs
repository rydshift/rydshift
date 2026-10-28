// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlSession {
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
}

impl UrlSession {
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
    absent: Absent,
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

    /// `Foundation.URLSession.AsyncBytes.makeAsyncIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeAsyncIterator()"))]
    pub fn make_async_iterator(&self) -> UrlSessionAsyncBytesIterator {
        match self.absent {}
    }
}

/// `Foundation.URLSession.AsyncBytes.Iterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLSession.AsyncBytes.Iterator")
)]
pub struct UrlSessionAsyncBytesIterator {
    absent: Absent,
}

impl Clone for UrlSessionAsyncBytesIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.URLSession.AuthChallengeDisposition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.URLSession.AuthChallengeDisposition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlSessionAuthChallengeDisposition(pub isize);

impl UrlSessionAuthChallengeDisposition {
    /// `Foundation.URLSession.AuthChallengeDisposition.useCredential`.
    pub const USE_CREDENTIAL: UrlSessionAuthChallengeDisposition =
        UrlSessionAuthChallengeDisposition(0);

    /// `Foundation.URLSession.AuthChallengeDisposition.performDefaultHandling`.
    pub const PERFORM_DEFAULT_HANDLING: UrlSessionAuthChallengeDisposition =
        UrlSessionAuthChallengeDisposition(1);

    /// `Foundation.URLSession.AuthChallengeDisposition.cancelAuthenticationChallenge`.
    pub const CANCEL_AUTHENTICATION_CHALLENGE: UrlSessionAuthChallengeDisposition =
        UrlSessionAuthChallengeDisposition(2);

    /// `Foundation.URLSession.AuthChallengeDisposition.rejectProtectionSpace`.
    pub const REJECT_PROTECTION_SPACE: UrlSessionAuthChallengeDisposition =
        UrlSessionAuthChallengeDisposition(3);
}

/// `Foundation.URLSessionConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionConfiguration")
)]
pub struct UrlSessionConfiguration {
    absent: Absent,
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
