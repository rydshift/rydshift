// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlAreaElement {
    /// `HTMLAreaElement.username`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "username"))]
    pub fn username(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.username`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "username"))]
    pub fn set_username(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.password`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "password"))]
    pub fn password(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.password`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "password"))]
    pub fn set_password(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.host`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "host"))]
    pub fn host(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.host`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "host"))]
    pub fn set_host(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.hostname`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hostname"))]
    pub fn hostname(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.hostname`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hostname"))]
    pub fn set_hostname(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.port`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "port"))]
    pub fn port(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.port`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "port"))]
    pub fn set_port(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlAreaElement {
    /// `HTMLAreaElement.pathname`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pathname"))]
    pub fn pathname(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.pathname`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "pathname"))]
    pub fn set_pathname(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.search`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "search"))]
    pub fn search(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.search`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "search"))]
    pub fn set_search(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.hash`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hash"))]
    pub fn hash(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.hash`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hash"))]
    pub fn set_hash(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.hreflang`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.HTMLAreaElement.hreflang`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hreflang"))]
    pub fn hreflang(&self, feature: crate::web::sys::features::HtmlAreaElementHreflang) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLAreaElement.hreflang`, written.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.HTMLAreaElement.hreflang`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hreflang"))]
    pub fn set_hreflang(
        &self,
        feature: crate::web::sys::features::HtmlAreaElementHreflang,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLAreaElement.type`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.HTMLAreaElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self, feature: crate::web::sys::features::HtmlAreaElementType) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLAreaElement.type`, written.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.HTMLAreaElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, feature: crate::web::sys::features::HtmlAreaElementType, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl HtmlAreaElement {
    /// `HTMLAreaElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.href`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "href"))]
    pub fn set_href(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.target`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "target"))]
    pub fn set_target(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
