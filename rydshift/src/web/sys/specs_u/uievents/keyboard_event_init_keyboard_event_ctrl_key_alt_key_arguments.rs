// What `uievents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The arguments of `KeyboardEvent::init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg_and_ctrl_key_and_alt_key`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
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

/// The arguments of `KeyboardEvent::init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg_and_ctrl_key_and_alt_key_and_shift_key`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct KeyboardEventInitKeyboardEventCtrlKeyAltKeyShiftKeyArguments<'a> {
    pub type_arg: &'a str,
    pub bubbles_arg: bool,
    pub cancelable_arg: bool,
    pub view_arg: Option<&'a Window>,
    pub key_arg: &'a str,
    pub location_arg: u32,
    pub ctrl_key: bool,
    pub alt_key: bool,
    pub shift_key: bool,
}

/// The arguments of `KeyboardEvent::init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg_and_ctrl_key_and_alt_key_and_shift_key_and_meta_key`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct KeyboardEventInitKeyboardEventCtrlKeyAltKeyShiftKeyMetaKeyArguments<'a> {
    pub type_arg: &'a str,
    pub bubbles_arg: bool,
    pub cancelable_arg: bool,
    pub view_arg: Option<&'a Window>,
    pub key_arg: &'a str,
    pub location_arg: u32,
    pub ctrl_key: bool,
    pub alt_key: bool,
    pub shift_key: bool,
    pub meta_key: bool,
}

impl KeyboardEvent {
    /// `new KeyboardEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "KeyboardEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<KeyboardEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new KeyboardEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "KeyboardEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &KeyboardEventInit,
    ) -> Result<KeyboardEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `KeyboardEvent.key`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "key"))]
    pub fn key(&self) -> String {
        match self.absent {}
    }

    /// `KeyboardEvent.code`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.code`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "code"))]
    pub fn code(&self, feature: crate::web::sys::features::KeyboardEventCode) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `KeyboardEvent.location`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "location"))]
    pub fn location(&self) -> u32 {
        match self.absent {}
    }

    /// `KeyboardEvent.ctrlKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ctrlKey"))]
    pub fn ctrl_key(&self) -> bool {
        match self.absent {}
    }

    /// `KeyboardEvent.shiftKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shiftKey"))]
    pub fn shift_key(&self) -> bool {
        match self.absent {}
    }

    /// `KeyboardEvent.altKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "altKey"))]
    pub fn alt_key(&self) -> bool {
        match self.absent {}
    }

    /// `KeyboardEvent.metaKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "metaKey"))]
    pub fn meta_key(&self) -> bool {
        match self.absent {}
    }

    /// `KeyboardEvent.repeat`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.repeat`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "repeat"))]
    pub fn repeat(&self, feature: crate::web::sys::features::KeyboardEventRepeat) -> bool {
        let _ = feature;
        match self.absent {}
    }
}
