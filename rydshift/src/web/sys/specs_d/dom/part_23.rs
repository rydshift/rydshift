// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TreeWalker {
    /// `TreeWalker.previousNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "previousNode", throws))]
    pub fn previous_node(&self) -> Result<Option<Node>, TreeWalkerPreviousNodeError> {
        match self.absent {}
    }

    /// `TreeWalker.nextNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "nextNode", throws))]
    pub fn next_node(&self) -> Result<Option<Node>, TreeWalkerNextNodeError> {
        match self.absent {}
    }
}

/// `DOMTokenList`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMTokenList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMTokenList"))]
pub struct DomTokenList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DomTokenList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomTokenList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomTokenList {}

impl Handle for DomTokenList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomTokenList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMTokenList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DomTokenList {
    /// `DOMTokenList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `DOMTokenList.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<String> {
        let _ = index;
        match self.absent {}
    }

    /// `DOMTokenList.contains`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "contains"))]
    pub fn contains(&self, token: &str) -> bool {
        let _ = token;
        match self.absent {}
    }

    /// `DOMTokenList.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add", throws, variadic))]
    pub fn add(&self, tokens: &[&str]) -> Result<(), DomTokenListAddError> {
        let _ = tokens;
        match self.absent {}
    }

    /// `DOMTokenList.remove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "remove", throws, variadic))]
    pub fn remove(&self, tokens: &[&str]) -> Result<(), DomTokenListRemoveError> {
        let _ = tokens;
        match self.absent {}
    }

    /// `DOMTokenList.toggle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toggle", throws))]
    pub fn toggle(&self, token: &str) -> Result<bool, DomTokenListToggleError> {
        let _ = token;
        match self.absent {}
    }

    /// `DOMTokenList.toggle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toggle", throws))]
    pub fn toggle_with_force(
        &self,
        token: &str,
        force: bool,
    ) -> Result<bool, DomTokenListToggleError> {
        let _ = (token, force);
        match self.absent {}
    }

    /// `DOMTokenList.replace`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replace", throws))]
    pub fn replace(&self, token: &str, new_token: &str) -> Result<bool, DomTokenListReplaceError> {
        let _ = (token, new_token);
        match self.absent {}
    }

    /// `DOMTokenList.supports`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "supports", throws))]
    pub fn supports(&self, token: &str) -> Result<bool, JsError> {
        let _ = token;
        match self.absent {}
    }

    /// `DOMTokenList.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }
}

impl DomTokenList {
    /// `DOMTokenList.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMTokenList.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<String> {
        match self.absent {}
    }
}

/// `XPathResult`: [MDN](https://developer.mozilla.org/docs/Web/API/XPathResult).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XPathResult"))]
pub struct XPathResult {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XPathResult {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XPathResult {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XPathResult {}

impl Handle for XPathResult {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XPathResult {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XPathResult"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
