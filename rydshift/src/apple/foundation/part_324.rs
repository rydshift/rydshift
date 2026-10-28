// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlSessionTask {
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
}

impl UrlSessionTask {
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

/// `Foundation.URLSessionTaskMetrics`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionTaskMetrics")
)]
pub struct UrlSessionTaskMetrics {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionTaskMetrics {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionTaskMetrics {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLSessionTaskMetrics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionTaskMetrics> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionTaskMetrics) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionTaskMetrics {
    /// `Foundation.URLSessionTaskMetrics.transactionMetrics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transactionMetrics"))]
    pub fn transaction_metrics(&self) -> Vec<UrlSessionTaskTransactionMetrics> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskMetrics.taskInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "taskInterval"))]
    pub fn task_interval(&self) -> DateInterval {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskMetrics.redirectCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "redirectCount"))]
    pub fn redirect_count(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.URLSessionTaskMetrics.DomainResolutionProtocol`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.URLSessionTaskMetrics.DomainResolutionProtocol")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlSessionTaskMetricsDomainResolutionProtocol(pub isize);

impl UrlSessionTaskMetricsDomainResolutionProtocol {
    /// `Foundation.URLSessionTaskMetrics.DomainResolutionProtocol.unknown`.
    pub const UNKNOWN: UrlSessionTaskMetricsDomainResolutionProtocol =
        UrlSessionTaskMetricsDomainResolutionProtocol(0);

    /// `Foundation.URLSessionTaskMetrics.DomainResolutionProtocol.udp`.
    pub const UDP: UrlSessionTaskMetricsDomainResolutionProtocol =
        UrlSessionTaskMetricsDomainResolutionProtocol(1);

    /// `Foundation.URLSessionTaskMetrics.DomainResolutionProtocol.tcp`.
    pub const TCP: UrlSessionTaskMetricsDomainResolutionProtocol =
        UrlSessionTaskMetricsDomainResolutionProtocol(2);

    /// `Foundation.URLSessionTaskMetrics.DomainResolutionProtocol.tls`.
    pub const TLS: UrlSessionTaskMetricsDomainResolutionProtocol =
        UrlSessionTaskMetricsDomainResolutionProtocol(3);

    /// `Foundation.URLSessionTaskMetrics.DomainResolutionProtocol.https`.
    pub const HTTPS: UrlSessionTaskMetricsDomainResolutionProtocol =
        UrlSessionTaskMetricsDomainResolutionProtocol(4);
}
