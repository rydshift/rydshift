// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Sanitizer {
    /// `new Sanitizer(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.Sanitizer`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Sanitizer", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::Sanitizer,
    ) -> Result<Sanitizer, TypeError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `new Sanitizer(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.Sanitizer`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Sanitizer", throws))]
    pub fn new_with_configuration(
        scope: &Window,
        feature: crate::web::sys::features::Sanitizer,
        configuration: SanitizerConfigOrSanitizerPresets,
    ) -> Result<Sanitizer, TypeError> {
        let _ = (feature, configuration);
        match scope.absent {}
    }

    /// `Sanitizer.get`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.get`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get"))]
    pub fn get(&self) -> SanitizerConfig {
        match self.absent {}
    }

    /// `Sanitizer.allowElement`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.allowElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "allowElement"))]
    pub fn allow_element(&self, element: SanitizerElementWithAttributes) -> bool {
        let _ = element;
        match self.absent {}
    }

    /// `Sanitizer.removeElement`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.removeElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeElement"))]
    pub fn remove_element(&self, element: SanitizerElement) -> bool {
        let _ = element;
        match self.absent {}
    }

    /// `Sanitizer.replaceElementWithChildren`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.replaceElementWithChildren`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceElementWithChildren"))]
    pub fn replace_element_with_children(&self, element: SanitizerElement) -> bool {
        let _ = element;
        match self.absent {}
    }

    /// `Sanitizer.allowProcessingInstruction`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sanitizer.allowProcessingInstruction`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "allowProcessingInstruction"))]
    pub fn allow_processing_instruction(
        &self,
        feature: crate::web::sys::features::SanitizerAllowProcessingInstruction,
        pi: SanitizerPi,
    ) -> bool {
        let _ = (feature, pi);
        match self.absent {}
    }

    /// `Sanitizer.removeProcessingInstruction`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sanitizer.removeProcessingInstruction`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeProcessingInstruction"))]
    pub fn remove_processing_instruction(
        &self,
        feature: crate::web::sys::features::SanitizerRemoveProcessingInstruction,
        pi: SanitizerPi,
    ) -> bool {
        let _ = (feature, pi);
        match self.absent {}
    }

    /// `Sanitizer.allowAttribute`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.allowAttribute`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "allowAttribute"))]
    pub fn allow_attribute(&self, attribute: SanitizerAttribute) -> bool {
        let _ = attribute;
        match self.absent {}
    }

    /// `Sanitizer.removeAttribute`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.removeAttribute`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeAttribute"))]
    pub fn remove_attribute(&self, attribute: SanitizerAttribute) -> bool {
        let _ = attribute;
        match self.absent {}
    }
}

impl Sanitizer {
    /// `Sanitizer.setComments`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.setComments`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setComments"))]
    pub fn set_comments(&self, allow: bool) -> bool {
        let _ = allow;
        match self.absent {}
    }

    /// `Sanitizer.setDataAttributes`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.setDataAttributes`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setDataAttributes"))]
    pub fn set_data_attributes(&self, allow: bool) -> bool {
        let _ = allow;
        match self.absent {}
    }

    /// `Sanitizer.removeUnsafe`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer.removeUnsafe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeUnsafe"))]
    pub fn remove_unsafe(&self) -> bool {
        match self.absent {}
    }
}

/// `Navigator`: [MDN](https://developer.mozilla.org/docs/Web/API/Navigator).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Navigator"))]
pub struct Navigator {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Navigator {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Navigator {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Navigator {}

impl Handle for Navigator {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Navigator {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Navigator"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
