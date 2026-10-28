// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ProcessingInstruction`: [MDN](https://developer.mozilla.org/docs/Web/API/ProcessingInstruction).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ProcessingInstruction"))]
pub struct ProcessingInstruction {
    pub(in crate::web::sys) parent: CharacterData,
}

impl std::ops::Deref for ProcessingInstruction {
    type Target = CharacterData;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CharacterData {
        &self.parent
    }
}

impl Clone for ProcessingInstruction {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ProcessingInstruction {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ProcessingInstruction {}

impl Handle for ProcessingInstruction {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ProcessingInstruction {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ProcessingInstruction"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ProcessingInstruction {
    /// `ProcessingInstruction.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(&self) -> String {
        match self.absent {}
    }

    /// `ProcessingInstruction.hasAttributes`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.hasAttributes`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hasAttributes"))]
    pub fn has_attributes(
        &self,
        feature: crate::web::sys::features::ProcessingInstructionHasAttributes,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `ProcessingInstruction.getAttributeNames`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.getAttributeNames`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttributeNames"))]
    pub fn get_attribute_names(
        &self,
        feature: crate::web::sys::features::ProcessingInstructionGetAttributeNames,
    ) -> Vec<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `ProcessingInstruction.getAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.getAttribute`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttribute"))]
    pub fn get_attribute(
        &self,
        feature: crate::web::sys::features::ProcessingInstructionGetAttribute,
        name: &str,
    ) -> Option<String> {
        let _ = (feature, name);
        match self.absent {}
    }

    /// `ProcessingInstruction.setAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.setAttribute`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setAttribute", throws))]
    pub fn set_attribute(
        &self,
        feature: crate::web::sys::features::ProcessingInstructionSetAttribute,
        name: &str,
        value: &str,
    ) -> Result<(), ProcessingInstructionSetAttributeError> {
        let _ = (feature, name, value);
        match self.absent {}
    }

    /// `ProcessingInstruction.removeAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.removeAttribute`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeAttribute", throws))]
    pub fn remove_attribute(
        &self,
        feature: crate::web::sys::features::ProcessingInstructionRemoveAttribute,
        name: &str,
    ) -> Result<(), IndexSizeError> {
        let _ = (feature, name);
        match self.absent {}
    }

    /// `ProcessingInstruction.toggleAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.toggleAttribute`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toggleAttribute", throws))]
    pub fn toggle_attribute(
        &self,
        feature: crate::web::sys::features::ProcessingInstructionToggleAttribute,
        name: &str,
    ) -> Result<bool, ProcessingInstructionToggleAttributeError> {
        let _ = (feature, name);
        match self.absent {}
    }

    /// `ProcessingInstruction.toggleAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.toggleAttribute`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toggleAttribute", throws))]
    pub fn toggle_attribute_with_force(
        &self,
        feature: crate::web::sys::features::ProcessingInstructionToggleAttribute,
        name: &str,
        force: bool,
    ) -> Result<bool, ProcessingInstructionToggleAttributeError> {
        let _ = (feature, name, force);
        match self.absent {}
    }

    /// `ProcessingInstruction.hasAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.hasAttribute`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hasAttribute"))]
    pub fn has_attribute(
        &self,
        feature: crate::web::sys::features::ProcessingInstructionHasAttribute,
        name: &str,
    ) -> bool {
        let _ = (feature, name);
        match self.absent {}
    }
}

/// `Comment`: [MDN](https://developer.mozilla.org/docs/Web/API/Comment).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Comment"))]
pub struct Comment {
    pub(in crate::web::sys) parent: CharacterData,
}

impl std::ops::Deref for Comment {
    type Target = CharacterData;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CharacterData {
        &self.parent
    }
}

impl Clone for Comment {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Comment {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Comment {}

impl Handle for Comment {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Comment {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Comment"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
