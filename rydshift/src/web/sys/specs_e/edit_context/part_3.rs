// What `edit-context` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TextFormatUpdateEvent {
    /// `new TextFormatUpdateEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormatUpdateEvent.TextFormatUpdateEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TextFormatUpdateEvent"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::TextFormatUpdateEvent,
        type_: &str,
    ) -> TextFormatUpdateEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new TextFormatUpdateEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormatUpdateEvent.TextFormatUpdateEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TextFormatUpdateEvent"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::web::sys::features::TextFormatUpdateEvent,
        type_: &str,
        options: &TextFormatUpdateEventInit,
    ) -> TextFormatUpdateEvent {
        let _ = (feature, type_, options);
        match scope.absent {}
    }

    /// `TextFormatUpdateEvent.getTextFormats`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormatUpdateEvent.getTextFormats`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTextFormats"))]
    pub fn get_text_formats(&self) -> Vec<TextFormat> {
        match self.absent {}
    }
}

/// `CharacterBoundsUpdateEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/CharacterBoundsUpdateEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CharacterBoundsUpdateEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CharacterBoundsUpdateEvent"))]
pub struct CharacterBoundsUpdateEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for CharacterBoundsUpdateEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for CharacterBoundsUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CharacterBoundsUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CharacterBoundsUpdateEvent {}

impl Handle for CharacterBoundsUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CharacterBoundsUpdateEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "CharacterBoundsUpdateEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CharacterBoundsUpdateEvent {
    /// `new CharacterBoundsUpdateEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CharacterBoundsUpdateEvent.CharacterBoundsUpdateEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "CharacterBoundsUpdateEvent")
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::CharacterBoundsUpdateEvent,
        type_: &str,
    ) -> CharacterBoundsUpdateEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new CharacterBoundsUpdateEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CharacterBoundsUpdateEvent.CharacterBoundsUpdateEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "CharacterBoundsUpdateEvent")
    )]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::web::sys::features::CharacterBoundsUpdateEvent,
        type_: &str,
        options: &CharacterBoundsUpdateEventInit,
    ) -> CharacterBoundsUpdateEvent {
        let _ = (feature, type_, options);
        match scope.absent {}
    }

    /// `CharacterBoundsUpdateEvent.rangeStart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CharacterBoundsUpdateEvent.rangeStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rangeStart"))]
    pub fn range_start(&self) -> u32 {
        match self.absent {}
    }

    /// `CharacterBoundsUpdateEvent.rangeEnd`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CharacterBoundsUpdateEvent.rangeEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rangeEnd"))]
    pub fn range_end(&self) -> u32 {
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.editContext`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLElement.editContext`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "editContext"))]
    pub fn edit_context(
        &self,
        feature: crate::web::sys::features::HtmlElementEditContext,
    ) -> Option<EditContext> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.editContext`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLElement.editContext`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "editContext"))]
    pub fn set_edit_context(
        &self,
        feature: crate::web::sys::features::HtmlElementEditContext,
        value: Option<&EditContext>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `EditContextInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct EditContextInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "text"))]
    pub text: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "selectionStart"))]
    pub selection_start: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "selectionEnd"))]
    pub selection_end: Option<u32>,
}

/// The dictionary `TextUpdateEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TextUpdateEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "updateRangeStart"))]
    pub update_range_start: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "updateRangeEnd"))]
    pub update_range_end: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "text"))]
    pub text: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "selectionStart"))]
    pub selection_start: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "selectionEnd"))]
    pub selection_end: Option<u32>,
}

/// The dictionary `TextFormatInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TextFormatInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rangeStart"))]
    pub range_start: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rangeEnd"))]
    pub range_end: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "underlineStyle"))]
    pub underline_style: Option<UnderlineStyle>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "underlineThickness"))]
    pub underline_thickness: Option<UnderlineThickness>,
}
