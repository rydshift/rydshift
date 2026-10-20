// What `uievents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl FocusEvent {
    /// `new FocusEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "FocusEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<FocusEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new FocusEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "FocusEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &FocusEventInit,
    ) -> Result<FocusEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `FocusEvent.relatedTarget`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "relatedTarget"))]
    pub fn related_target(&self) -> Option<EventTarget> {
        match self.absent {}
    }
}

/// `InputEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/InputEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "InputEvent"))]
pub struct InputEvent {
    pub(in crate::sys) parent: UiEvent,
}

impl std::ops::Deref for InputEvent {
    type Target = UiEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &UiEvent {
        &self.parent
    }
}

impl Clone for InputEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for InputEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for InputEvent {}

impl Handle for InputEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for InputEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "InputEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl InputEvent {
    /// `new InputEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "InputEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<InputEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new InputEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "InputEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &InputEventInit,
    ) -> Result<InputEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `InputEvent.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "data"))]
    pub fn data(&self) -> Option<String> {
        match self.absent {}
    }

    /// `InputEvent.isComposing`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.InputEvent.isComposing`).
    #[cfg_attr(rydshift, rydshift::host(getter = "isComposing"))]
    pub fn is_composing(&self, feature: crate::features::InputEventIsComposing) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `InputEvent.inputType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "inputType"))]
    pub fn input_type(&self) -> String {
        match self.absent {}
    }
}

/// `KeyboardEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/KeyboardEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "KeyboardEvent"))]
pub struct KeyboardEvent {
    pub(in crate::sys) parent: UiEvent,
}

impl std::ops::Deref for KeyboardEvent {
    type Target = UiEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &UiEvent {
        &self.parent
    }
}

impl Clone for KeyboardEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for KeyboardEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for KeyboardEvent {}

impl Handle for KeyboardEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for KeyboardEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "KeyboardEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// The arguments of `KeyboardEvent::init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct KeyboardEventInitKeyboardEventArguments<'a> {
    pub type_arg: &'a str,
    pub bubbles_arg: bool,
    pub cancelable_arg: bool,
    pub view_arg: Option<&'a Window>,
    pub key_arg: &'a str,
    pub location_arg: u32,
}

/// The arguments of `KeyboardEvent::init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg_and_ctrl_key`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct KeyboardEventInitKeyboardEventCtrlKeyArguments<'a> {
    pub type_arg: &'a str,
    pub bubbles_arg: bool,
    pub cancelable_arg: bool,
    pub view_arg: Option<&'a Window>,
    pub key_arg: &'a str,
    pub location_arg: u32,
    pub ctrl_key: bool,
}

/// The arguments of `KeyboardEvent::init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg_and_ctrl_key_and_alt_key`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct KeyboardEventInitKeyboardEventCtrlKeyAltKeyArguments<'a> {
    pub type_arg: &'a str,
    pub bubbles_arg: bool,
    pub cancelable_arg: bool,
    pub view_arg: Option<&'a Window>,
    pub key_arg: &'a str,
    pub location_arg: u32,
    pub ctrl_key: bool,
    pub alt_key: bool,
}
