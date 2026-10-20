// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ProcessingInstruction`: [MDN](https://developer.mozilla.org/docs/Web/API/ProcessingInstruction).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "ProcessingInstruction"))]
pub struct ProcessingInstruction {
    pub(in crate::sys) parent: CharacterData,
}

impl std::ops::Deref for ProcessingInstruction {
    type Target = CharacterData;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &CharacterData {
        &self.parent
    }
}

impl Clone for ProcessingInstruction {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ProcessingInstruction {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ProcessingInstruction {}

impl Handle for ProcessingInstruction {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ProcessingInstruction {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ProcessingInstruction"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ProcessingInstruction {
    /// `ProcessingInstruction.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "target"))]
    pub fn target(&self) -> String {
        match self.absent {}
    }

    /// `ProcessingInstruction.hasAttributes`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.hasAttributes`).
    #[cfg_attr(rydshift, rydshift::host(method = "hasAttributes"))]
    pub fn has_attributes(
        &self,
        feature: crate::features::ProcessingInstructionHasAttributes,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `ProcessingInstruction.getAttributeNames`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.getAttributeNames`).
    #[cfg_attr(rydshift, rydshift::host(method = "getAttributeNames"))]
    pub fn get_attribute_names(
        &self,
        feature: crate::features::ProcessingInstructionGetAttributeNames,
    ) -> Vec<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `ProcessingInstruction.getAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.getAttribute`).
    #[cfg_attr(rydshift, rydshift::host(method = "getAttribute"))]
    pub fn get_attribute(
        &self,
        feature: crate::features::ProcessingInstructionGetAttribute,
        name: &str,
    ) -> Option<String> {
        let _ = (feature, name);
        match self.absent {}
    }

    /// `ProcessingInstruction.setAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.setAttribute`).
    #[cfg_attr(rydshift, rydshift::host(method = "setAttribute", throws))]
    pub fn set_attribute(
        &self,
        feature: crate::features::ProcessingInstructionSetAttribute,
        name: &str,
        value: &str,
    ) -> Result<(), ProcessingInstructionSetAttributeError> {
        let _ = (feature, name, value);
        match self.absent {}
    }

    /// `ProcessingInstruction.removeAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.removeAttribute`).
    #[cfg_attr(rydshift, rydshift::host(method = "removeAttribute", throws))]
    pub fn remove_attribute(
        &self,
        feature: crate::features::ProcessingInstructionRemoveAttribute,
        name: &str,
    ) -> Result<(), IndexSizeError> {
        let _ = (feature, name);
        match self.absent {}
    }

    /// `ProcessingInstruction.toggleAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.toggleAttribute`).
    #[cfg_attr(rydshift, rydshift::host(method = "toggleAttribute", throws))]
    pub fn toggle_attribute(
        &self,
        feature: crate::features::ProcessingInstructionToggleAttribute,
        name: &str,
    ) -> Result<bool, ProcessingInstructionToggleAttributeError> {
        let _ = (feature, name);
        match self.absent {}
    }

    /// `ProcessingInstruction.toggleAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.toggleAttribute`).
    #[cfg_attr(rydshift, rydshift::host(method = "toggleAttribute", throws))]
    pub fn toggle_attribute_with_force(
        &self,
        feature: crate::features::ProcessingInstructionToggleAttribute,
        name: &str,
        force: bool,
    ) -> Result<bool, ProcessingInstructionToggleAttributeError> {
        let _ = (feature, name, force);
        match self.absent {}
    }

    /// `ProcessingInstruction.hasAttribute`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.hasAttribute`).
    #[cfg_attr(rydshift, rydshift::host(method = "hasAttribute"))]
    pub fn has_attribute(
        &self,
        feature: crate::features::ProcessingInstructionHasAttribute,
        name: &str,
    ) -> bool {
        let _ = (feature, name);
        match self.absent {}
    }
}

/// `Comment`: [MDN](https://developer.mozilla.org/docs/Web/API/Comment).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "Comment"))]
pub struct Comment {
    pub(in crate::sys) parent: CharacterData,
}

impl std::ops::Deref for Comment {
    type Target = CharacterData;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &CharacterData {
        &self.parent
    }
}

impl Clone for Comment {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Comment {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Comment {}

impl Handle for Comment {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Comment {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Comment"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
