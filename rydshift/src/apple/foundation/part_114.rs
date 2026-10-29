// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UrlSessionTask {
    /// `Foundation.URLSessionTask.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> UrlSessionTaskState {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.suspend()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "suspend()"))]
    pub fn suspend(&self) {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.resume()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resume()"))]
    pub fn resume(&self) {
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.priority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "priority"))]
    pub fn priority(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionTask.priority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "priority", set))]
    pub fn set_priority(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.prefersIncrementalDelivery`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersIncrementalDelivery")
    )]
    pub fn prefers_incremental_delivery(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionTask.prefersIncrementalDelivery`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersIncrementalDelivery", set)
    )]
    pub fn set_prefers_incremental_delivery(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionTask.defaultPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultPriority"))]
    pub fn default_priority(platform: Platform) -> f32 {
        platform.never()
    }

    /// `Foundation.URLSessionTask.lowPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lowPriority"))]
    pub fn low_priority(platform: Platform) -> f32 {
        platform.never()
    }

    /// `Foundation.URLSessionTask.highPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "highPriority"))]
    pub fn high_priority(platform: Platform) -> f32 {
        platform.never()
    }
}
