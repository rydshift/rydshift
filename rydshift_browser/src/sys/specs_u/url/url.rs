// What `url` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `URL`: [MDN](https://developer.mozilla.org/docs/Web/API/URL).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "URL"))]
pub struct Url {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Url {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Url {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Url {}

impl Handle for Url {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Url {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "URL"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Url {
    /// `new URL(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "URL", throws))]
    pub fn new(scope: &Global, url: &str) -> Result<Url, TypeError> {
        let _ = url;
        match scope.absent {}
    }

    /// `new URL(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "URL", throws))]
    pub fn new_with_base(scope: &Global, url: &str, base: &str) -> Result<Url, TypeError> {
        let _ = (url, base);
        match scope.absent {}
    }

    /// `URL.parse`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URL.parse_static`).
    #[cfg_attr(rydshift, rydshift::host(static_method = "URL.parse", throws))]
    pub fn parse(
        scope: &Global,
        feature: crate::features::UrlParse,
        url: &str,
    ) -> Result<Option<Url>, TypeError> {
        let _ = (feature, url);
        match scope.absent {}
    }

    /// `URL.parse`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URL.parse_static`).
    #[cfg_attr(rydshift, rydshift::host(static_method = "URL.parse", throws))]
    pub fn parse_with_base(
        scope: &Global,
        feature: crate::features::UrlParse,
        url: &str,
        base: &str,
    ) -> Result<Option<Url>, TypeError> {
        let _ = (feature, url, base);
        match scope.absent {}
    }

    /// `URL.canParse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(static_method = "URL.canParse"))]
    pub fn can_parse(scope: &Global, url: &str) -> bool {
        let _ = url;
        match scope.absent {}
    }

    /// `URL.canParse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(static_method = "URL.canParse"))]
    pub fn can_parse_with_base(scope: &Global, url: &str, base: &str) -> bool {
        let _ = (url, base);
        match scope.absent {}
    }

    /// `URL.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "href"))]
    pub fn href(&self) -> String {
        match self.absent {}
    }

    /// `URL.href`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "href", throws))]
    pub fn set_href(&self, value: &str) -> Result<(), TypeError> {
        let _ = value;
        match self.absent {}
    }

    /// `URL.origin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "origin"))]
    pub fn origin(&self) -> String {
        match self.absent {}
    }

    /// `URL.protocol`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "protocol"))]
    pub fn protocol(&self) -> String {
        match self.absent {}
    }
}

impl Url {
    /// `URL.protocol`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "protocol"))]
    pub fn set_protocol(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `URL.username`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "username"))]
    pub fn username(&self) -> String {
        match self.absent {}
    }

    /// `URL.username`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "username"))]
    pub fn set_username(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `URL.password`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "password"))]
    pub fn password(&self) -> String {
        match self.absent {}
    }

    /// `URL.password`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "password"))]
    pub fn set_password(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `URL.host`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "host"))]
    pub fn host(&self) -> String {
        match self.absent {}
    }

    /// `URL.host`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "host"))]
    pub fn set_host(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `URL.hostname`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "hostname"))]
    pub fn hostname(&self) -> String {
        match self.absent {}
    }

    /// `URL.hostname`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "hostname"))]
    pub fn set_hostname(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `URL.port`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "port"))]
    pub fn port(&self) -> String {
        match self.absent {}
    }
}
