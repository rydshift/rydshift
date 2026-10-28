// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlResponse {
    /// `Foundation.URLResponse.init(url:mimeType:expectedContentLength:textEncodingName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:mimeType:expectedContentLength:textEncodingName:)")
    )]
    pub fn with_url_mime_type_expected_content_length_text_encoding_name(
        platform: Platform,
        url: &Url,
        mime_type: Option<&str>,
        length: isize,
        name: Option<&str>,
    ) -> UrlResponse {
        let _ = (url, mime_type, length, name);
        platform.never()
    }

    /// `Foundation.URLResponse.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.URLResponse.mimeType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mimeType"))]
    pub fn mime_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResponse.expectedContentLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "expectedContentLength"))]
    pub fn expected_content_length(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.URLResponse.textEncodingName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textEncodingName"))]
    pub fn text_encoding_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResponse.suggestedFilename`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "suggestedFilename"))]
    pub fn suggested_filename(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResponse.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UrlResponse> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.URLResponse.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlResponse {
        platform.never()
    }

    /// `Foundation.URLResponse.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.URLResponse.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.URLSession`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.URLSession"))]
pub struct UrlSession {
    pub(crate) absent: Absent,
}

impl Clone for UrlSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSession {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSession> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSession {
    /// `Foundation.URLSession.dataTaskPublisher(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dataTaskPublisher(for:)"))]
    pub fn data_task_publisher_for_url(&self, url: &Url) -> UrlSessionDataTaskPublisher {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.URLSession.dataTaskPublisher(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dataTaskPublisher(for:)"))]
    pub fn data_task_publisher_for_url_request(
        &self,
        request: &UrlRequest,
    ) -> UrlSessionDataTaskPublisher {
        let _ = request;
        match self.absent {}
    }

    /// `Foundation.URLSession.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> UrlSession {
        platform.never()
    }

    /// `Foundation.URLSession.init(configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(configuration:)"))]
    pub fn with_configuration(
        platform: Platform,
        configuration: &UrlSessionConfiguration,
    ) -> UrlSession {
        let _ = configuration;
        platform.never()
    }

    /// `Foundation.URLSession.init(configuration:delegate:delegateQueue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(configuration:delegate:delegateQueue:)")
    )]
    pub fn with_configuration_delegate_delegate_queue(
        platform: Platform,
        configuration: &UrlSessionConfiguration,
        delegate: Option<&AnyUrlSessionDelegate>,
        queue: Option<&OperationQueue>,
    ) -> UrlSession {
        let _ = (configuration, delegate, queue);
        platform.never()
    }

    /// `Foundation.URLSession.delegateQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegateQueue"))]
    pub fn delegate_queue(&self) -> OperationQueue {
        match self.absent {}
    }

    /// `Foundation.URLSession.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUrlSessionDelegate> {
        match self.absent {}
    }

    /// `Foundation.URLSession.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> UrlSessionConfiguration {
        match self.absent {}
    }

    /// `Foundation.URLSession.sessionDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sessionDescription"))]
    pub fn session_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLSession.sessionDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sessionDescription", set))]
    pub fn set_session_description(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
