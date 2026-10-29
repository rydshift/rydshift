// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
