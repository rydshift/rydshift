// What `edit-context` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TextUpdateEvent {
    /// `new TextUpdateEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextUpdateEvent.TextUpdateEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TextUpdateEvent"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::TextUpdateEvent,
        type_: &str,
    ) -> TextUpdateEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new TextUpdateEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextUpdateEvent.TextUpdateEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TextUpdateEvent"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::web::sys::features::TextUpdateEvent,
        type_: &str,
        options: &TextUpdateEventInit,
    ) -> TextUpdateEvent {
        let _ = (feature, type_, options);
        match scope.absent {}
    }

    /// `TextUpdateEvent.updateRangeStart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextUpdateEvent.updateRangeStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "updateRangeStart"))]
    pub fn update_range_start(&self) -> u32 {
        match self.absent {}
    }

    /// `TextUpdateEvent.updateRangeEnd`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextUpdateEvent.updateRangeEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "updateRangeEnd"))]
    pub fn update_range_end(&self) -> u32 {
        match self.absent {}
    }

    /// `TextUpdateEvent.text`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextUpdateEvent.text`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "text"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }

    /// `TextUpdateEvent.selectionStart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextUpdateEvent.selectionStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectionStart"))]
    pub fn selection_start(&self) -> u32 {
        match self.absent {}
    }

    /// `TextUpdateEvent.selectionEnd`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextUpdateEvent.selectionEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectionEnd"))]
    pub fn selection_end(&self) -> u32 {
        match self.absent {}
    }
}

/// `TextFormat`: [MDN](https://developer.mozilla.org/docs/Web/API/TextFormat).
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormat`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextFormat"))]
pub struct TextFormat {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TextFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextFormat {}

impl Handle for TextFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextFormat"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TextFormat {
    /// `new TextFormat(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormat.TextFormat`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TextFormat"))]
    pub fn new(scope: &Window, feature: crate::web::sys::features::TextFormat) -> TextFormat {
        let _ = feature;
        match scope.absent {}
    }

    /// `new TextFormat(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormat.TextFormat`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TextFormat"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::web::sys::features::TextFormat,
        options: &TextFormatInit,
    ) -> TextFormat {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `TextFormat.rangeStart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormat.rangeStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rangeStart"))]
    pub fn range_start(&self) -> u32 {
        match self.absent {}
    }

    /// `TextFormat.rangeEnd`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormat.rangeEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rangeEnd"))]
    pub fn range_end(&self) -> u32 {
        match self.absent {}
    }

    /// `TextFormat.underlineStyle`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormat.underlineStyle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "underlineStyle"))]
    pub fn underline_style(&self) -> UnderlineStyle {
        match self.absent {}
    }

    /// `TextFormat.underlineThickness`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormat.underlineThickness`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "underlineThickness"))]
    pub fn underline_thickness(&self) -> UnderlineThickness {
        match self.absent {}
    }
}

/// `TextFormatUpdateEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/TextFormatUpdateEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormatUpdateEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextFormatUpdateEvent"))]
pub struct TextFormatUpdateEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for TextFormatUpdateEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for TextFormatUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextFormatUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextFormatUpdateEvent {}

impl Handle for TextFormatUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextFormatUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextFormatUpdateEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
