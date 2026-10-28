// What `edit-context` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EditContext`: [MDN](https://developer.mozilla.org/docs/Web/API/EditContext).
/// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EditContext"))]
pub struct EditContext {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for EditContext {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for EditContext {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EditContext {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EditContext {}

impl Handle for EditContext {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EditContext {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "EditContext"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl EditContext {
    /// `new EditContext(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.EditContext`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "EditContext"))]
    pub fn new(scope: &Window, feature: crate::web::sys::features::EditContext) -> EditContext {
        let _ = feature;
        match scope.absent {}
    }

    /// `new EditContext(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.EditContext`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "EditContext"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::web::sys::features::EditContext,
        options: &EditContextInit,
    ) -> EditContext {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `EditContext.updateText`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.updateText`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateText"))]
    pub fn update_text(&self, range_start: u32, range_end: u32, text: &str) {
        let _ = (range_start, range_end, text);
        match self.absent {}
    }

    /// `EditContext.updateSelection`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.updateSelection`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateSelection"))]
    pub fn update_selection(&self, start: u32, end: u32) {
        let _ = (start, end);
        match self.absent {}
    }

    /// `EditContext.updateControlBounds`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.updateControlBounds`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateControlBounds"))]
    pub fn update_control_bounds(&self, control_bounds: &DomRect) {
        let _ = control_bounds;
        match self.absent {}
    }

    /// `EditContext.updateSelectionBounds`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.updateSelectionBounds`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateSelectionBounds"))]
    pub fn update_selection_bounds(&self, selection_bounds: &DomRect) {
        let _ = selection_bounds;
        match self.absent {}
    }

    /// `EditContext.updateCharacterBounds`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.updateCharacterBounds`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateCharacterBounds"))]
    pub fn update_character_bounds(&self, range_start: u32, character_bounds: &[DomRect]) {
        let _ = (range_start, character_bounds);
        match self.absent {}
    }

    /// `EditContext.attachedElements`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.attachedElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "attachedElements"))]
    pub fn attached_elements(&self) -> Vec<HtmlElement> {
        match self.absent {}
    }

    /// `EditContext.text`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.text`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "text"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }

    /// `EditContext.selectionStart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.selectionStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectionStart"))]
    pub fn selection_start(&self) -> u32 {
        match self.absent {}
    }
}
