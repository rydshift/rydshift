// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DOMImplementation`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMImplementation).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "DOMImplementation"))]
pub struct DomImplementation {
    pub(in crate::sys) absent: Absent,
}

impl Clone for DomImplementation {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomImplementation {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomImplementation {}

impl Handle for DomImplementation {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomImplementation {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "DOMImplementation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DomImplementation {
    /// `DOMImplementation.createDocumentType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createDocumentType", throws))]
    pub fn create_document_type(
        &self,
        name: &str,
        public_id: &str,
        system_id: &str,
    ) -> Result<DocumentType, InvalidCharacterError> {
        let _ = (name, public_id, system_id);
        match self.absent {}
    }

    /// `DOMImplementation.createDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createDocument", throws))]
    pub fn create_document(
        &self,
        namespace: Option<&str>,
        qualified_name: &str,
    ) -> Result<XmlDocument, DomImplementationCreateDocumentError> {
        let _ = (namespace, qualified_name);
        match self.absent {}
    }

    /// `DOMImplementation.createDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createDocument", throws))]
    pub fn create_document_with_doctype(
        &self,
        namespace: Option<&str>,
        qualified_name: &str,
        doctype: Option<&DocumentType>,
    ) -> Result<XmlDocument, DomImplementationCreateDocumentError> {
        let _ = (namespace, qualified_name, doctype);
        match self.absent {}
    }

    /// `DOMImplementation.createHTMLDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createHTMLDocument", throws))]
    pub fn create_html_document(
        &self,
    ) -> Result<Document, DomImplementationCreateHtmlDocumentError> {
        match self.absent {}
    }

    /// `DOMImplementation.createHTMLDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createHTMLDocument", throws))]
    pub fn create_html_document_with_title(
        &self,
        title: &str,
    ) -> Result<Document, DomImplementationCreateHtmlDocumentError> {
        let _ = title;
        match self.absent {}
    }

    /// `DOMImplementation.hasFeature`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DOMImplementation.hasFeature`).
    #[cfg_attr(rydshift, rydshift::host(method = "hasFeature"))]
    pub fn has_feature(&self) -> bool {
        match self.absent {}
    }
}

/// `DocumentType`: [MDN](https://developer.mozilla.org/docs/Web/API/DocumentType).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "DocumentType"))]
pub struct DocumentType {
    pub(in crate::sys) parent: Node,
}

impl std::ops::Deref for DocumentType {
    type Target = Node;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Node {
        &self.parent
    }
}

impl Clone for DocumentType {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DocumentType {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DocumentType {}

impl Handle for DocumentType {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DocumentType {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "DocumentType"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DocumentType {
    /// `DocumentType.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `DocumentType.publicId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "publicId"))]
    pub fn public_id(&self) -> String {
        match self.absent {}
    }

    /// `DocumentType.systemId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "systemId"))]
    pub fn system_id(&self) -> String {
        match self.absent {}
    }

    /// `DocumentType.before`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "before", throws, variadic))]
    pub fn before(&self, nodes: &[NodeOrString]) -> Result<(), DocumentTypeBeforeError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `DocumentType.after`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "after", throws, variadic))]
    pub fn after(&self, nodes: &[NodeOrString]) -> Result<(), DocumentTypeAfterError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `DocumentType.replaceWith`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "replaceWith", throws, variadic))]
    pub fn replace_with(&self, nodes: &[NodeOrString]) -> Result<(), DocumentTypeReplaceWithError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `DocumentType.remove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "remove"))]
    pub fn remove(&self) {
        match self.absent {}
    }
}
