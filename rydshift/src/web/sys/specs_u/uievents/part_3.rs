// What `uievents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl KeyboardEvent {
    /// `KeyboardEvent.isComposing`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.KeyboardEvent.isComposing`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isComposing"))]
    pub fn is_composing(
        &self,
        feature: crate::web::sys::features::KeyboardEventIsComposing,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `KeyboardEvent.getModifierState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getModifierState"))]
    pub fn get_modifier_state(&self, key_arg: &str) -> bool {
        let _ = key_arg;
        match self.absent {}
    }

    /// `KeyboardEvent.initKeyboardEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initKeyboardEvent", throws))]
    pub fn init_keyboard_event(
        &self,
        feature: crate::web::sys::features::KeyboardEventInitKeyboardEvent,
        type_arg: &str,
    ) -> Result<(), JsError> {
        let _ = (feature, type_arg);
        match self.absent {}
    }

    /// `KeyboardEvent.initKeyboardEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initKeyboardEvent", throws))]
    pub fn init_keyboard_event_with_bubbles_arg(
        &self,
        feature: crate::web::sys::features::KeyboardEventInitKeyboardEvent,
        type_arg: &str,
        bubbles_arg: bool,
    ) -> Result<(), JsError> {
        let _ = (feature, type_arg, bubbles_arg);
        match self.absent {}
    }

    /// `KeyboardEvent.initKeyboardEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initKeyboardEvent", throws))]
    pub fn init_keyboard_event_with_bubbles_arg_and_cancelable_arg(
        &self,
        feature: crate::web::sys::features::KeyboardEventInitKeyboardEvent,
        type_arg: &str,
        bubbles_arg: bool,
        cancelable_arg: bool,
    ) -> Result<(), JsError> {
        let _ = (feature, type_arg, bubbles_arg, cancelable_arg);
        match self.absent {}
    }

    /// `KeyboardEvent.initKeyboardEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initKeyboardEvent", throws))]
    pub fn init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg(
        &self,
        feature: crate::web::sys::features::KeyboardEventInitKeyboardEvent,
        type_arg: &str,
        bubbles_arg: bool,
        cancelable_arg: bool,
        view_arg: Option<&Window>,
    ) -> Result<(), JsError> {
        let _ = (feature, type_arg, bubbles_arg, cancelable_arg, view_arg);
        match self.absent {}
    }

    /// `KeyboardEvent.initKeyboardEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initKeyboardEvent", throws))]
    pub fn init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg(
        &self,
        feature: crate::web::sys::features::KeyboardEventInitKeyboardEvent,
        type_arg: &str,
        bubbles_arg: bool,
        cancelable_arg: bool,
        view_arg: Option<&Window>,
        key_arg: &str,
    ) -> Result<(), JsError> {
        let _ = (
            feature,
            type_arg,
            bubbles_arg,
            cancelable_arg,
            view_arg,
            key_arg,
        );
        match self.absent {}
    }

    /// `KeyboardEvent.initKeyboardEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initKeyboardEvent", throws))]
    pub fn init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg(
        &self,
        feature: crate::web::sys::features::KeyboardEventInitKeyboardEvent,
        arguments: KeyboardEventInitKeyboardEventArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `KeyboardEvent.initKeyboardEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initKeyboardEvent", throws))]
    pub fn init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg_and_ctrl_key(
        &self,
        feature: crate::web::sys::features::KeyboardEventInitKeyboardEvent,
        arguments: KeyboardEventInitKeyboardEventCtrlKeyArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `KeyboardEvent.initKeyboardEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initKeyboardEvent", throws))]
    pub fn init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg_and_ctrl_key_and_alt_key(
        &self,
        feature: crate::web::sys::features::KeyboardEventInitKeyboardEvent,
        arguments: KeyboardEventInitKeyboardEventCtrlKeyAltKeyArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }
}

impl KeyboardEvent {
    /// `KeyboardEvent.initKeyboardEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initKeyboardEvent", throws))]
    pub fn init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg_and_ctrl_key_and_alt_key_and_shift_key(
        &self,
        feature: crate::web::sys::features::KeyboardEventInitKeyboardEvent,
        arguments: KeyboardEventInitKeyboardEventCtrlKeyAltKeyShiftKeyArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `KeyboardEvent.initKeyboardEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.initKeyboardEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initKeyboardEvent", throws))]
    pub fn init_keyboard_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_key_arg_and_location_arg_and_ctrl_key_and_alt_key_and_shift_key_and_meta_key(
        &self,
        feature: crate::web::sys::features::KeyboardEventInitKeyboardEvent,
        arguments: KeyboardEventInitKeyboardEventCtrlKeyAltKeyShiftKeyMetaKeyArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `KeyboardEvent.charCode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.charCode`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "charCode"))]
    pub fn char_code(&self) -> u32 {
        match self.absent {}
    }

    /// `KeyboardEvent.keyCode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.KeyboardEvent.keyCode`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "keyCode"))]
    pub fn key_code(&self) -> u32 {
        match self.absent {}
    }
}
