// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.lastModified`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastModified"))]
    pub fn last_modified(&self) -> String {
        match self.absent {}
    }

    /// `Document.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "readyState"))]
    pub fn ready_state(&self) -> DocumentReadyState {
        match self.absent {}
    }

    /// `Document.title`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// `Document.title`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "title"))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.dir`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dir"))]
    pub fn dir(&self) -> String {
        match self.absent {}
    }

    /// `Document.dir`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "dir"))]
    pub fn set_dir(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.body`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "body"))]
    pub fn body(&self) -> Option<HtmlElement> {
        match self.absent {}
    }

    /// `Document.body`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "body", throws))]
    pub fn set_body(&self, value: Option<&HtmlElement>) -> Result<(), DocumentSetBodyError> {
        let _ = value;
        match self.absent {}
    }

    /// `Document.head`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "head"))]
    pub fn head(&self) -> Option<HtmlHeadElement> {
        match self.absent {}
    }

    /// `Document.images`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "images"))]
    pub fn images(&self) -> HtmlCollection {
        match self.absent {}
    }
}

impl Document {
    /// `Document.embeds`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "embeds"))]
    pub fn embeds(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.plugins`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "plugins"))]
    pub fn plugins(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.links`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "links"))]
    pub fn links(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.forms`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "forms"))]
    pub fn forms(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.scripts`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scripts"))]
    pub fn scripts(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.getElementsByName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getElementsByName"))]
    pub fn get_elements_by_name(&self, element_name: &str) -> NodeList {
        let _ = element_name;
        match self.absent {}
    }

    /// `Document.currentScript`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentScript"))]
    pub fn current_script(&self) -> Option<HtmlOrSvgScriptElement> {
        match self.absent {}
    }

    /// `Document.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws))]
    pub fn open(&self) -> Result<Document, JsError> {
        match self.absent {}
    }

    /// `Document.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws))]
    pub fn open_with_str(&self, unused_1: &str) -> Result<Document, JsError> {
        let _ = unused_1;
        match self.absent {}
    }

    /// `Document.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws))]
    pub fn open_with_str_and_str(
        &self,
        unused_1: &str,
        unused_2: &str,
    ) -> Result<Document, JsError> {
        let _ = (unused_1, unused_2);
        match self.absent {}
    }
}
