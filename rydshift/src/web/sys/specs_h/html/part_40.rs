// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlAnchorElement {
    /// `HTMLAnchorElement.hostname`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hostname"))]
    pub fn hostname(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.hostname`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hostname"))]
    pub fn set_hostname(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.port`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "port"))]
    pub fn port(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.port`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "port"))]
    pub fn set_port(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.pathname`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pathname"))]
    pub fn pathname(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.pathname`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "pathname"))]
    pub fn set_pathname(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.search`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "search"))]
    pub fn search(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.search`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "search"))]
    pub fn set_search(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.hash`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hash"))]
    pub fn hash(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.hash`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hash"))]
    pub fn set_hash(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlAnchorElement {
    /// `HTMLAnchorElement.hreflang`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hreflang"))]
    pub fn hreflang(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.hreflang`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hreflang"))]
    pub fn set_hreflang(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.href`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "href"))]
    pub fn set_href(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.target`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "target"))]
    pub fn set_target(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLDataElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLDataElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLDataElement"))]
pub struct HtmlDataElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlDataElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlDataElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlDataElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlDataElement {}

impl Handle for HtmlDataElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlDataElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLDataElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlDataElement {
    /// `HTMLDataElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLDataElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
