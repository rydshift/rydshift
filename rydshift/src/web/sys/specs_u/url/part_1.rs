// What `url` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Url {
    /// `URL.port`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "port"))]
    pub fn set_port(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `URL.pathname`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pathname"))]
    pub fn pathname(&self) -> String {
        match self.absent {}
    }

    /// `URL.pathname`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "pathname"))]
    pub fn set_pathname(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `URL.search`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "search"))]
    pub fn search(&self) -> String {
        match self.absent {}
    }

    /// `URL.search`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "search"))]
    pub fn set_search(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `URL.searchParams`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "searchParams"))]
    pub fn search_params(&self) -> UrlSearchParams {
        match self.absent {}
    }

    /// `URL.hash`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hash"))]
    pub fn hash(&self) -> String {
        match self.absent {}
    }

    /// `URL.hash`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hash"))]
    pub fn set_hash(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `URL.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> String {
        match self.absent {}
    }
}

/// `URLSearchParams`: [MDN](https://developer.mozilla.org/docs/Web/API/URLSearchParams).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "URLSearchParams"))]
pub struct UrlSearchParams {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UrlSearchParams {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UrlSearchParams {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UrlSearchParams {}

impl Handle for UrlSearchParams {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UrlSearchParams {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "URLSearchParams"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UrlSearchParams {
    /// `new URLSearchParams(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "URLSearchParams", throws))]
    pub fn new(scope: &Global) -> Result<UrlSearchParams, TypeError> {
        match scope.absent {}
    }

    /// `new URLSearchParams(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "URLSearchParams", throws))]
    pub fn new_with_init(
        scope: &Global,
        init: StringSequenceSequenceOrStringRecordOrString,
    ) -> Result<UrlSearchParams, TypeError> {
        let _ = init;
        match scope.absent {}
    }

    /// `URLSearchParams.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `URLSearchParams.append`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append"))]
    pub fn append(&self, name: &str, value: &str) {
        let _ = (name, value);
        match self.absent {}
    }

    /// `URLSearchParams.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete"))]
    pub fn delete(&self, name: &str) {
        let _ = name;
        match self.absent {}
    }

    /// `URLSearchParams.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete"))]
    pub fn delete_with_value(&self, name: &str, value: &str) {
        let _ = (name, value);
        match self.absent {}
    }

    /// `URLSearchParams.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get"))]
    pub fn get(&self, name: &str) -> Option<String> {
        let _ = name;
        match self.absent {}
    }

    /// `URLSearchParams.getAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll"))]
    pub fn get_all(&self, name: &str) -> Vec<String> {
        let _ = name;
        match self.absent {}
    }

    /// `URLSearchParams.has`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, name: &str) -> bool {
        let _ = name;
        match self.absent {}
    }

    /// `URLSearchParams.has`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has_with_value(&self, name: &str, value: &str) -> bool {
        let _ = (name, value);
        match self.absent {}
    }
}
