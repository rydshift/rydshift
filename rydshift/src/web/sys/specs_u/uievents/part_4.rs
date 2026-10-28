// What `uievents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl KeyboardEvent {
    /// `KeyboardEvent.DOM_KEY_LOCATION_STANDARD`.
    pub const DOM_KEY_LOCATION_STANDARD: u32 = 0x00;

    /// `KeyboardEvent.DOM_KEY_LOCATION_LEFT`.
    pub const DOM_KEY_LOCATION_LEFT: u32 = 0x01;

    /// `KeyboardEvent.DOM_KEY_LOCATION_RIGHT`.
    pub const DOM_KEY_LOCATION_RIGHT: u32 = 0x02;

    /// `KeyboardEvent.DOM_KEY_LOCATION_NUMPAD`.
    pub const DOM_KEY_LOCATION_NUMPAD: u32 = 0x03;
}

/// `CompositionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/CompositionEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CompositionEvent"))]
pub struct CompositionEvent {
    pub(in crate::web::sys) parent: UiEvent,
}

impl std::ops::Deref for CompositionEvent {
    type Target = UiEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &UiEvent {
        &self.parent
    }
}

impl Clone for CompositionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CompositionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CompositionEvent {}

impl Handle for CompositionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CompositionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CompositionEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CompositionEvent {
    /// `new CompositionEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CompositionEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<CompositionEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new CompositionEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CompositionEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &CompositionEventInit,
    ) -> Result<CompositionEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `CompositionEvent.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> String {
        match self.absent {}
    }

    /// `CompositionEvent.initCompositionEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CompositionEvent.initCompositionEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initCompositionEvent"))]
    pub fn init_composition_event(&self, type_arg: &str) {
        let _ = type_arg;
        match self.absent {}
    }

    /// `CompositionEvent.initCompositionEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CompositionEvent.initCompositionEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initCompositionEvent"))]
    pub fn init_composition_event_with_bubbles_arg(&self, type_arg: &str, bubbles_arg: bool) {
        let _ = (type_arg, bubbles_arg);
        match self.absent {}
    }

    /// `CompositionEvent.initCompositionEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CompositionEvent.initCompositionEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initCompositionEvent"))]
    pub fn init_composition_event_with_bubbles_arg_and_cancelable_arg(
        &self,
        type_arg: &str,
        bubbles_arg: bool,
        cancelable_arg: bool,
    ) {
        let _ = (type_arg, bubbles_arg, cancelable_arg);
        match self.absent {}
    }
}

/// `TextEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/TextEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TextEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextEvent"))]
pub struct TextEvent {
    pub(in crate::web::sys) parent: UiEvent,
}

impl std::ops::Deref for TextEvent {
    type Target = UiEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &UiEvent {
        &self.parent
    }
}

impl Clone for TextEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextEvent {}

impl Handle for TextEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
