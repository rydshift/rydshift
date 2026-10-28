// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UrlSessionTaskTransactionMetrics {
    /// `Foundation.URLSessionTaskTransactionMetrics.localPort`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localPort"))]
    pub fn local_port(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.remotePort`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "remotePort"))]
    pub fn remote_port(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.request`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "request"))]
    pub fn request(&self) -> UrlRequest {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.response`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "response"))]
    pub fn response(&self) -> Option<UrlResponse> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.fetchStartDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fetchStartDate"))]
    pub fn fetch_start_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.domainLookupStartDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "domainLookupStartDate"))]
    pub fn domain_lookup_start_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.domainLookupEndDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "domainLookupEndDate"))]
    pub fn domain_lookup_end_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.connectStartDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "connectStartDate"))]
    pub fn connect_start_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.secureConnectionStartDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secureConnectionStartDate"))]
    pub fn secure_connection_start_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.secureConnectionEndDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secureConnectionEndDate"))]
    pub fn secure_connection_end_date(&self) -> Option<Date> {
        match self.absent {}
    }
}

impl UrlSessionTaskTransactionMetrics {
    /// `Foundation.URLSessionTaskTransactionMetrics.connectEndDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "connectEndDate"))]
    pub fn connect_end_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.requestStartDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requestStartDate"))]
    pub fn request_start_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.requestEndDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requestEndDate"))]
    pub fn request_end_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.responseStartDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "responseStartDate"))]
    pub fn response_start_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.responseEndDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "responseEndDate"))]
    pub fn response_end_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.networkProtocolName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "networkProtocolName"))]
    pub fn network_protocol_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.isProxyConnection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isProxyConnection"))]
    pub fn is_proxy_connection(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.isReusedConnection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isReusedConnection"))]
    pub fn is_reused_connection(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.resourceFetchType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resourceFetchType"))]
    pub fn resource_fetch_type(&self) -> UrlSessionTaskMetricsResourceFetchType {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.countOfRequestHeaderBytesSent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfRequestHeaderBytesSent")
    )]
    pub fn count_of_request_header_bytes_sent(&self) -> i64 {
        match self.absent {}
    }
}
