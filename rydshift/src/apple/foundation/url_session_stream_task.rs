// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.URLSessionStreamTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionStreamTask")
)]
pub struct UrlSessionStreamTask {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionStreamTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionStreamTask {
    /// The value as a `Foundation.URLSessionTask`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_url_session_task(&self) -> UrlSessionTask {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLSessionStreamTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionStreamTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionStreamTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionStreamTask {
    /// `Foundation.URLSessionStreamTask.captureStreams()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "captureStreams()"))]
    pub fn capture_streams(&self) {
        match self.absent {}
    }

    /// `Foundation.URLSessionStreamTask.closeWrite()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closeWrite()"))]
    pub fn close_write(&self) {
        match self.absent {}
    }

    /// `Foundation.URLSessionStreamTask.closeRead()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closeRead()"))]
    pub fn close_read(&self) {
        match self.absent {}
    }

    /// `Foundation.URLSessionStreamTask.startSecureConnection()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startSecureConnection()"))]
    pub fn start_secure_connection(&self) {
        match self.absent {}
    }
}

/// `Foundation.URLSessionTask`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.URLSessionTask"))]
pub struct UrlSessionTask {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionTask {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLSessionTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionTask {
    /// `Foundation.URLSessionTask.taskIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "taskIdentifier"))]
    pub fn task_identifier(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.originalRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "originalRequest"))]
    pub fn original_request(&self) -> Option<UrlRequest> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.currentRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentRequest"))]
    pub fn current_request(&self) -> Option<UrlRequest> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.response`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "response"))]
    pub fn response(&self) -> Option<UrlResponse> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.progress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progress"))]
    pub fn progress(&self) -> Progress {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.earliestBeginDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "earliestBeginDate"))]
    pub fn earliest_begin_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionTask.earliestBeginDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "earliestBeginDate", set))]
    pub fn set_earliest_begin_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.countOfBytesClientExpectsToSend`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfBytesClientExpectsToSend")
    )]
    pub fn count_of_bytes_client_expects_to_send(&self) -> i64 {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionTask.countOfBytesClientExpectsToSend`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfBytesClientExpectsToSend", set)
    )]
    pub fn set_count_of_bytes_client_expects_to_send(&self, value: i64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.countOfBytesClientExpectsToReceive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfBytesClientExpectsToReceive")
    )]
    pub fn count_of_bytes_client_expects_to_receive(&self) -> i64 {
        match self.absent {}
    }
}
