// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any Foundation.URLSessionTaskDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.URLSessionTaskDelegate")
)]
pub struct AnyUrlSessionTaskDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUrlSessionTaskDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUrlSessionTaskDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUrlSessionTaskDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUrlSessionTaskDelegate {
    /// An object that conforms to `Foundation.URLSessionTaskDelegate` by `value`'s impl of `UrlSessionTaskDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UrlSessionTaskDelegate>(main: MainThread, value: T) -> AnyUrlSessionTaskDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.URLSessionTaskDelegate`, which a type conforms to through an adapter: `AnyUrlSessionTaskDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.URLSessionTaskDelegate")
)]
pub trait UrlSessionTaskDelegate: Sized + 'static {}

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

/// `Foundation.URLSessionTaskMetrics.ResourceFetchType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.URLSessionTaskMetrics.ResourceFetchType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlSessionTaskMetricsResourceFetchType(pub isize);

impl UrlSessionTaskMetricsResourceFetchType {
    /// `Foundation.URLSessionTaskMetrics.ResourceFetchType.unknown`.
    pub const UNKNOWN: UrlSessionTaskMetricsResourceFetchType =
        UrlSessionTaskMetricsResourceFetchType(0);

    /// `Foundation.URLSessionTaskMetrics.ResourceFetchType.networkLoad`.
    pub const NETWORK_LOAD: UrlSessionTaskMetricsResourceFetchType =
        UrlSessionTaskMetricsResourceFetchType(1);

    /// `Foundation.URLSessionTaskMetrics.ResourceFetchType.localCache`.
    pub const LOCAL_CACHE: UrlSessionTaskMetricsResourceFetchType =
        UrlSessionTaskMetricsResourceFetchType(3);
}

/// `Foundation.URLSessionTask.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.URLSessionTask.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlSessionTaskState(pub isize);

impl UrlSessionTaskState {
    /// `Foundation.URLSessionTask.State.running`.
    pub const RUNNING: UrlSessionTaskState = UrlSessionTaskState(0);

    /// `Foundation.URLSessionTask.State.suspended`.
    pub const SUSPENDED: UrlSessionTaskState = UrlSessionTaskState(1);

    /// `Foundation.URLSessionTask.State.canceling`.
    pub const CANCELING: UrlSessionTaskState = UrlSessionTaskState(2);

    /// `Foundation.URLSessionTask.State.completed`.
    pub const COMPLETED: UrlSessionTaskState = UrlSessionTaskState(3);
}

/// `Foundation.URLSessionTaskTransactionMetrics`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionTaskTransactionMetrics")
)]
pub struct UrlSessionTaskTransactionMetrics {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionTaskTransactionMetrics {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionTaskTransactionMetrics {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLSessionTaskTransactionMetrics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionTaskTransactionMetrics> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionTaskTransactionMetrics) -> bool {
        let _ = other;
        match self.absent {}
    }
}
