// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.URLSessionTask.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUrlSessionTaskDelegate> {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionTask.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUrlSessionTaskDelegate>) {
        let _ = value;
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
}

impl UrlSessionTask {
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

    /// Sets `Foundation.URLSessionTask.countOfBytesClientExpectsToReceive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfBytesClientExpectsToReceive", set)
    )]
    pub fn set_count_of_bytes_client_expects_to_receive(&self, value: i64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.countOfBytesSent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "countOfBytesSent"))]
    pub fn count_of_bytes_sent(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.countOfBytesReceived`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "countOfBytesReceived"))]
    pub fn count_of_bytes_received(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.countOfBytesExpectedToSend`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfBytesExpectedToSend")
    )]
    pub fn count_of_bytes_expected_to_send(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.countOfBytesExpectedToReceive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfBytesExpectedToReceive")
    )]
    pub fn count_of_bytes_expected_to_receive(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.taskDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "taskDescription"))]
    pub fn task_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionTask.taskDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "taskDescription", set))]
    pub fn set_task_description(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.cancel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel()"))]
    pub fn cancel(&self) {
        match self.absent {}
    }
}
