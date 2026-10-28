// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `new Document(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Document", throws))]
    pub fn new(scope: &Window) -> Result<Document, JsError> {
        match scope.absent {}
    }

    /// `Document.implementation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "implementation", throws))]
    pub fn implementation(&self) -> Result<DomImplementation, JsError> {
        match self.absent {}
    }

    /// `Document.URL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "URL", throws))]
    pub fn url(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `Document.documentURI`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "documentURI", throws))]
    pub fn document_uri(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `Document.compatMode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "compatMode"))]
    pub fn compat_mode(&self) -> String {
        match self.absent {}
    }

    /// `Document.characterSet`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "characterSet"))]
    pub fn character_set(&self) -> String {
        match self.absent {}
    }

    /// `Document.contentType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "contentType"))]
    pub fn content_type(&self) -> String {
        match self.absent {}
    }

    /// `Document.doctype`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "doctype"))]
    pub fn doctype(&self) -> Option<DocumentType> {
        match self.absent {}
    }

    /// `Document.documentElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "documentElement"))]
    pub fn document_element(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Document.getElementsByTagName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getElementsByTagName"))]
    pub fn get_elements_by_tag_name(&self, qualified_name: &str) -> HtmlCollection {
        let _ = qualified_name;
        match self.absent {}
    }
}

impl Document {
    /// `Document.getElementsByTagNameNS`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getElementsByTagNameNS", throws)
    )]
    pub fn get_elements_by_tag_name_ns(
        &self,
        namespace: Option<&str>,
        local_name: &str,
    ) -> Result<HtmlCollection, JsError> {
        let _ = (namespace, local_name);
        match self.absent {}
    }

    /// `Document.getElementsByClassName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getElementsByClassName"))]
    pub fn get_elements_by_class_name(&self, class_names: &str) -> HtmlCollection {
        let _ = class_names;
        match self.absent {}
    }

    /// `Document.createElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createElement", throws))]
    pub fn create_element(&self, local_name: &str) -> Result<Element, DocumentCreateElementError> {
        let _ = local_name;
        match self.absent {}
    }

    /// `Document.createElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createElement", throws))]
    pub fn create_element_with_options(
        &self,
        local_name: &str,
        options: StringOrElementCreationOptions,
    ) -> Result<Element, DocumentCreateElementError> {
        let _ = (local_name, options);
        match self.absent {}
    }

    /// `Document.createElementNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createElementNS", throws))]
    pub fn create_element_ns(
        &self,
        namespace: Option<&str>,
        qualified_name: &str,
    ) -> Result<Element, JsError> {
        let _ = (namespace, qualified_name);
        match self.absent {}
    }

    /// `Document.createElementNS`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createElementNS", throws))]
    pub fn create_element_ns_with_options(
        &self,
        namespace: Option<&str>,
        qualified_name: &str,
        options: StringOrElementCreationOptions,
    ) -> Result<Element, JsError> {
        let _ = (namespace, qualified_name, options);
        match self.absent {}
    }

    /// `Document.createDocumentFragment`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createDocumentFragment"))]
    pub fn create_document_fragment(&self) -> DocumentFragment {
        match self.absent {}
    }

    /// `Document.createTextNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createTextNode"))]
    pub fn create_text_node(&self, data: &str) -> Text {
        let _ = data;
        match self.absent {}
    }

    /// `Document.createCDATASection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createCDATASection", throws))]
    pub fn create_cdata_section(
        &self,
        data: &str,
    ) -> Result<CdataSection, DocumentCreateCdataSectionError> {
        let _ = data;
        match self.absent {}
    }

    /// `Document.createComment`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createComment"))]
    pub fn create_comment(&self, data: &str) -> Comment {
        let _ = data;
        match self.absent {}
    }
}
