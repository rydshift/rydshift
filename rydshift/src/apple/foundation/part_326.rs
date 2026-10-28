// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlSession {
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
}

impl UrlSession {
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
    pub(crate) absent: Absent,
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
