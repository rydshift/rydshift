// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlSessionTaskTransactionMetrics {
    /// `Foundation.URLSessionTaskTransactionMetrics.countOfRequestBodyBytesSent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfRequestBodyBytesSent")
    )]
    pub fn count_of_request_body_bytes_sent(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.countOfRequestBodyBytesBeforeEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfRequestBodyBytesBeforeEncoding")
    )]
    pub fn count_of_request_body_bytes_before_encoding(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.countOfResponseHeaderBytesReceived`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfResponseHeaderBytesReceived")
    )]
    pub fn count_of_response_header_bytes_received(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.countOfResponseBodyBytesReceived`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfResponseBodyBytesReceived")
    )]
    pub fn count_of_response_body_bytes_received(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.countOfResponseBodyBytesAfterDecoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "countOfResponseBodyBytesAfterDecoding")
    )]
    pub fn count_of_response_body_bytes_after_decoding(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.localAddress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localAddress"))]
    pub fn local_address(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.remoteAddress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "remoteAddress"))]
    pub fn remote_address(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.isCellular`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCellular"))]
    pub fn is_cellular(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.isExpensive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExpensive"))]
    pub fn is_expensive(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.isConstrained`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isConstrained"))]
    pub fn is_constrained(&self) -> bool {
        match self.absent {}
    }
}

impl UrlSessionTaskTransactionMetrics {
    /// `Foundation.URLSessionTaskTransactionMetrics.isMultipath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMultipath"))]
    pub fn is_multipath(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.URLSessionTaskTransactionMetrics.domainResolutionProtocol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "domainResolutionProtocol"))]
    pub fn domain_resolution_protocol(&self) -> UrlSessionTaskMetricsDomainResolutionProtocol {
        match self.absent {}
    }
}

/// `Foundation.URLSessionUploadTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionUploadTask")
)]
pub struct UrlSessionUploadTask {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionUploadTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionUploadTask {
    /// The value as a `Foundation.URLSessionDataTask`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_url_session_data_task(&self) -> UrlSessionDataTask {
        match self.absent {}
    }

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

    /// The value, where `object` is a `Foundation.URLSessionUploadTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionUploadTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionUploadTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionUploadTask {
    /// `Foundation.URLSessionUploadTask.cancel(byProducingResumeData:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cancel(byProducingResumeData:)", callback = "hopped")
    )]
    pub fn cancel(&self, completion_handler: Box<dyn FnMut(Option<Vec<u8>>)>) {
        let _ = completion_handler;
        match self.absent {}
    }
}

/// `Foundation.URLSessionWebSocketTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionWebSocketTask")
)]
pub struct UrlSessionWebSocketTask {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionWebSocketTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionWebSocketTask {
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

    /// The value, where `object` is a `Foundation.URLSessionWebSocketTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionWebSocketTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionWebSocketTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionWebSocketTask {
    /// `Foundation.URLSessionWebSocketTask.cancel(with:reason:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel(with:reason:)"))]
    pub fn cancel(&self, close_code: UrlSessionWebSocketTaskCloseCode, reason: Option<&[u8]>) {
        let _ = (close_code, reason);
        match self.absent {}
    }

    /// `Foundation.URLSessionWebSocketTask.maximumMessageSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumMessageSize"))]
    pub fn maximum_message_size(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionWebSocketTask.maximumMessageSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumMessageSize", set))]
    pub fn set_maximum_message_size(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionWebSocketTask.closeCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "closeCode"))]
    pub fn close_code(&self) -> UrlSessionWebSocketTaskCloseCode {
        match self.absent {}
    }

    /// `Foundation.URLSessionWebSocketTask.closeReason`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "closeReason"))]
    pub fn close_reason(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }
}
