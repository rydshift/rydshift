// What `fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Headers`: [MDN](https://developer.mozilla.org/docs/Web/API/Headers).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Headers"))]
pub struct Headers {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Headers {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Headers {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Headers {}

impl Handle for Headers {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Headers {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Headers"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Headers {
    /// `new Headers(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Headers", throws))]
    pub fn new(scope: &Global) -> Result<Headers, TypeError> {
        match scope.absent {}
    }

    /// `new Headers(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Headers", throws))]
    pub fn new_with_init(scope: &Global, init: HeadersInit) -> Result<Headers, TypeError> {
        let _ = init;
        match scope.absent {}
    }

    /// `Headers.append`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append", throws))]
    pub fn append(&self, name: &str, value: &str) -> Result<(), JsError> {
        let _ = (name, value);
        match self.absent {}
    }

    /// `Headers.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete", throws))]
    pub fn delete(&self, name: &str) -> Result<(), TypeError> {
        let _ = name;
        match self.absent {}
    }

    /// `Headers.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws))]
    pub fn get(&self, name: &str) -> Result<Option<String>, TypeError> {
        let _ = name;
        match self.absent {}
    }

    /// `Headers.getSetCookie`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSetCookie"))]
    pub fn get_set_cookie(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Headers.has`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has", throws))]
    pub fn has(&self, name: &str) -> Result<bool, TypeError> {
        let _ = name;
        match self.absent {}
    }

    /// `Headers.set`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "set", throws))]
    pub fn set(&self, name: &str, value: &str) -> Result<(), TypeError> {
        let _ = (name, value);
        match self.absent {}
    }

    /// `Headers.entries`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, String)> {
        match self.absent {}
    }

    /// `Headers.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }
}

impl Headers {
    /// `Headers.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<String> {
        match self.absent {}
    }
}

/// `Request`: [MDN](https://developer.mozilla.org/docs/Web/API/Request).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Request"))]
pub struct Request {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Request {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Request {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Request {}

impl Handle for Request {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Request {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Request"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
