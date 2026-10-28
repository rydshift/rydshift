// What `edit-context` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl EditContext {
    /// `EditContext.selectionEnd`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.selectionEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectionEnd"))]
    pub fn selection_end(&self) -> u32 {
        match self.absent {}
    }

    /// `EditContext.characterBoundsRangeStart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.characterBoundsRangeStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "characterBoundsRangeStart"))]
    pub fn character_bounds_range_start(&self) -> u32 {
        match self.absent {}
    }

    /// `EditContext.characterBounds`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.characterBounds`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "characterBounds"))]
    pub fn character_bounds(&self) -> Vec<DomRect> {
        match self.absent {}
    }

    /// `EditContext.ontextupdate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.textupdate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontextupdate"))]
    pub fn ontextupdate(&self) -> JsValue {
        match self.absent {}
    }

    /// `EditContext.ontextupdate`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.textupdate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontextupdate"))]
    pub fn set_ontextupdate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `EditContext.ontextformatupdate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.textformatupdate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontextformatupdate"))]
    pub fn ontextformatupdate(&self) -> JsValue {
        match self.absent {}
    }

    /// `EditContext.ontextformatupdate`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.textformatupdate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontextformatupdate"))]
    pub fn set_ontextformatupdate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `EditContext.oncharacterboundsupdate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.characterboundsupdate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncharacterboundsupdate"))]
    pub fn oncharacterboundsupdate(&self) -> JsValue {
        match self.absent {}
    }

    /// `EditContext.oncharacterboundsupdate`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.characterboundsupdate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncharacterboundsupdate"))]
    pub fn set_oncharacterboundsupdate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `EditContext.oncompositionstart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.compositionstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncompositionstart"))]
    pub fn oncompositionstart(&self) -> JsValue {
        match self.absent {}
    }
}

impl EditContext {
    /// `EditContext.oncompositionstart`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.compositionstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncompositionstart"))]
    pub fn set_oncompositionstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `EditContext.oncompositionend`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.compositionend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncompositionend"))]
    pub fn oncompositionend(&self) -> JsValue {
        match self.absent {}
    }

    /// `EditContext.oncompositionend`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext.compositionend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncompositionend"))]
    pub fn set_oncompositionend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `TextUpdateEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/TextUpdateEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextUpdateEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextUpdateEvent"))]
pub struct TextUpdateEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for TextUpdateEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for TextUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextUpdateEvent {}

impl Handle for TextUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextUpdateEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
