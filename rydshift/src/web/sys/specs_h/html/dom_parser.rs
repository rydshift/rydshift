// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DOMParser`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMParser).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMParser"))]
pub struct DomParser {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DomParser {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomParser {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomParser {}

impl Handle for DomParser {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomParser {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMParser"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DomParser {
    /// `new DOMParser(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMParser", throws))]
    pub fn new(scope: &Window) -> Result<DomParser, JsError> {
        match scope.absent {}
    }

    /// `DOMParser.parseFromString`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "parseFromString", throws))]
    pub fn parse_from_string(
        &self,
        string: TrustedHtmlOrString,
        type_: DomParserSupportedType,
    ) -> Result<Document, JsError> {
        let _ = (string, type_);
        match self.absent {}
    }
}

/// `XMLSerializer`: [MDN](https://developer.mozilla.org/docs/Web/API/XMLSerializer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XMLSerializer"))]
pub struct XmlSerializer {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XmlSerializer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XmlSerializer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XmlSerializer {}

impl Handle for XmlSerializer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XmlSerializer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XMLSerializer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XmlSerializer {
    /// `new XMLSerializer(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XMLSerializer", throws))]
    pub fn new(scope: &Window) -> Result<XmlSerializer, JsError> {
        match scope.absent {}
    }

    /// `XMLSerializer.serializeToString`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "serializeToString", throws))]
    pub fn serialize_to_string(&self, root: &Node) -> Result<String, JsError> {
        let _ = root;
        match self.absent {}
    }
}

/// `Sanitizer`: [MDN](https://developer.mozilla.org/docs/Web/API/Sanitizer).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Sanitizer"))]
pub struct Sanitizer {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Sanitizer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Sanitizer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Sanitizer {}

impl Handle for Sanitizer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Sanitizer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Sanitizer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
