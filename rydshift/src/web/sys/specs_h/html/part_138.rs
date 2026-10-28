// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Location {
    /// `Location.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href", throws))]
    pub fn href(&self) -> Result<String, SecurityError> {
        match self.absent {}
    }

    /// `Location.href`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "href", throws))]
    pub fn set_href(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Location.origin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "origin", throws))]
    pub fn origin(&self) -> Result<String, SecurityError> {
        match self.absent {}
    }

    /// `Location.protocol`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "protocol", throws))]
    pub fn protocol(&self) -> Result<String, SecurityError> {
        match self.absent {}
    }

    /// `Location.protocol`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "protocol", throws))]
    pub fn set_protocol(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Location.host`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "host", throws))]
    pub fn host(&self) -> Result<String, SecurityError> {
        match self.absent {}
    }

    /// `Location.host`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "host", throws))]
    pub fn set_host(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Location.hostname`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hostname", throws))]
    pub fn hostname(&self) -> Result<String, SecurityError> {
        match self.absent {}
    }

    /// `Location.hostname`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hostname", throws))]
    pub fn set_hostname(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Location.port`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "port", throws))]
    pub fn port(&self) -> Result<String, SecurityError> {
        match self.absent {}
    }
}

impl Location {
    /// `Location.port`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "port", throws))]
    pub fn set_port(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Location.pathname`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pathname", throws))]
    pub fn pathname(&self) -> Result<String, SecurityError> {
        match self.absent {}
    }

    /// `Location.pathname`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "pathname", throws))]
    pub fn set_pathname(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Location.search`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "search", throws))]
    pub fn search(&self) -> Result<String, SecurityError> {
        match self.absent {}
    }

    /// `Location.search`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "search", throws))]
    pub fn set_search(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Location.hash`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hash", throws))]
    pub fn hash(&self) -> Result<String, SecurityError> {
        match self.absent {}
    }

    /// `Location.hash`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hash", throws))]
    pub fn set_hash(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Location.assign`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "assign", throws))]
    pub fn assign(&self, url: &str) -> Result<(), JsError> {
        let _ = url;
        match self.absent {}
    }

    /// `Location.replace`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replace", throws))]
    pub fn replace(&self, url: &str) -> Result<(), JsError> {
        let _ = url;
        match self.absent {}
    }

    /// `Location.reload`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reload", throws))]
    pub fn reload(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}

impl Location {
    /// `Location.ancestorOrigins`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Location.ancestorOrigins`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ancestorOrigins", throws))]
    pub fn ancestor_origins(
        &self,
        feature: crate::web::sys::features::LocationAncestorOrigins,
    ) -> Result<DomStringList, SecurityError> {
        let _ = feature;
        match self.absent {}
    }
}

/// `History`: [MDN](https://developer.mozilla.org/docs/Web/API/History).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "History"))]
pub struct History {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for History {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for History {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for History {}

impl Handle for History {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for History {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "History"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
