// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.XMLParser`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.XMLParser"))]
pub struct XmlParser {
    pub(crate) absent: Absent,
}

impl Clone for XmlParser {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl XmlParser {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.XMLParser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<XmlParser> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &XmlParser) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl XmlParser {
    /// `Foundation.XMLParser.init(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:)"))]
    pub fn with_contents_of(platform: Platform, url: &Url) -> Option<XmlParser> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.XMLParser.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> XmlParser {
        let _ = data;
        platform.never()
    }

    /// `Foundation.XMLParser.init(stream:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stream:)"))]
    pub fn with_stream(platform: Platform, stream: &InputStream) -> XmlParser {
        let _ = stream;
        platform.never()
    }

    /// `Foundation.XMLParser.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyXmlParserDelegate> {
        match self.absent {}
    }

    /// Sets `Foundation.XMLParser.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyXmlParserDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLParser.shouldProcessNamespaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldProcessNamespaces"))]
    pub fn should_process_namespaces(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.XMLParser.shouldProcessNamespaces`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldProcessNamespaces", set)
    )]
    pub fn set_should_process_namespaces(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLParser.shouldReportNamespacePrefixes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldReportNamespacePrefixes")
    )]
    pub fn should_report_namespace_prefixes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.XMLParser.shouldReportNamespacePrefixes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldReportNamespacePrefixes", set)
    )]
    pub fn set_should_report_namespace_prefixes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLParser.externalEntityResolvingPolicy`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "externalEntityResolvingPolicy")
    )]
    pub fn external_entity_resolving_policy(&self) -> XmlParserExternalEntityResolvingPolicy {
        match self.absent {}
    }
}

impl XmlParser {
    /// Sets `Foundation.XMLParser.externalEntityResolvingPolicy`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "externalEntityResolvingPolicy", set)
    )]
    pub fn set_external_entity_resolving_policy(
        &self,
        value: XmlParserExternalEntityResolvingPolicy,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLParser.parse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "parse()"))]
    pub fn parse(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.XMLParser.abortParsing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "abortParsing()"))]
    pub fn abort_parsing(&self) {
        match self.absent {}
    }

    /// `Foundation.XMLParser.shouldResolveExternalEntities`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldResolveExternalEntities")
    )]
    pub fn should_resolve_external_entities(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.XMLParser.shouldResolveExternalEntities`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldResolveExternalEntities", set)
    )]
    pub fn set_should_resolve_external_entities(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.XMLParser.publicID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "publicID"))]
    pub fn public_id(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.XMLParser.systemID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemID"))]
    pub fn system_id(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.XMLParser.lineNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineNumber"))]
    pub fn line_number(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.XMLParser.columnNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "columnNumber"))]
    pub fn column_number(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.XMLParser.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }
}

impl XmlParser {
    /// `Foundation.XMLParser.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> XmlParser {
        platform.never()
    }
}

/// `any Foundation.XMLParserDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.XMLParserDelegate")
)]
pub struct AnyXmlParserDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyXmlParserDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyXmlParserDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyXmlParserDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyXmlParserDelegate {
    /// An object that conforms to `Foundation.XMLParserDelegate` by `value`'s impl of `XmlParserDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: XmlParserDelegate>(main: MainThread, value: T) -> AnyXmlParserDelegate {
        let _ = value;
        main.never()
    }
}
