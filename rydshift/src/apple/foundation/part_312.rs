// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlParseStrategy {
    /// `Foundation.URL.ParseStrategy.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URL.ParseStrategy.parse(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "parse(_:)", throws))]
    pub fn parse(&self, value: &str) -> Result<Url, Error> {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.URLProtectionSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLProtectionSpace")
)]
pub struct UrlProtectionSpace {
    pub(crate) absent: Absent,
}

impl Clone for UrlProtectionSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlProtectionSpace {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLProtectionSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlProtectionSpace> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlProtectionSpace) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlProtectionSpace {
    /// `Foundation.URLProtectionSpace.init(host:port:protocol:realm:authenticationMethod:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(host:port:protocol:realm:authenticationMethod:)")
    )]
    pub fn with_host_port_protocol_realm_authentication_method(
        platform: Platform,
        host: &str,
        port: isize,
        protocol: Option<&str>,
        realm: Option<&str>,
        authentication_method: Option<&str>,
    ) -> UrlProtectionSpace {
        let _ = (host, port, protocol, realm, authentication_method);
        platform.never()
    }

    /// `Foundation.URLProtectionSpace.init(proxyHost:port:type:realm:authenticationMethod:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(proxyHost:port:type:realm:authenticationMethod:)")
    )]
    pub fn with_proxy_host_port_type_realm_authentication_method(
        platform: Platform,
        host: &str,
        port: isize,
        type_: Option<&str>,
        realm: Option<&str>,
        authentication_method: Option<&str>,
    ) -> UrlProtectionSpace {
        let _ = (host, port, type_, realm, authentication_method);
        platform.never()
    }

    /// `Foundation.URLProtectionSpace.realm`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "realm"))]
    pub fn realm(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.receivesCredentialSecurely`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "receivesCredentialSecurely")
    )]
    pub fn receives_credential_securely(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.host`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host"))]
    pub fn host(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "port"))]
    pub fn port(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.proxyType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "proxyType"))]
    pub fn proxy_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.protocol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "protocol"))]
    pub fn protocol(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.authenticationMethod`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "authenticationMethod"))]
    pub fn authentication_method(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.isProxy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isProxy()"))]
    pub fn is_proxy(&self) -> bool {
        match self.absent {}
    }
}

impl UrlProtectionSpace {
    /// `Foundation.URLProtectionSpace.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UrlProtectionSpace> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.URLProtectionSpace.distinguishedNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "distinguishedNames"))]
    pub fn distinguished_names(&self) -> Option<Vec<Vec<u8>>> {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlProtectionSpace {
        platform.never()
    }

    /// `Foundation.URLProtectionSpace.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.URLProtocol`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.URLProtocol"))]
pub struct UrlProtocol {
    pub(crate) absent: Absent,
}

impl Clone for UrlProtocol {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlProtocol {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLProtocol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlProtocol> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlProtocol) -> bool {
        let _ = other;
        match self.absent {}
    }
}
