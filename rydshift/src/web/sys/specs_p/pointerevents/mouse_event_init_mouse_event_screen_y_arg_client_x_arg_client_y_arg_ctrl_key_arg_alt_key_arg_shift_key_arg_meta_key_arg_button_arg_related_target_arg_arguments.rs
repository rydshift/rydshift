// What `pointerevents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The arguments of `MouseEvent::init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg_and_alt_key_arg_and_shift_key_arg_and_meta_key_arg_and_button_arg_and_related_target_arg`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgAltKeyArgShiftKeyArgMetaKeyArgButtonArgRelatedTargetArgArguments<
    'a,
> {
    pub type_arg: &'a str,
    pub bubbles_arg: bool,
    pub cancelable_arg: bool,
    pub view_arg: Option<&'a Window>,
    pub detail_arg: i32,
    pub screen_x_arg: i32,
    pub screen_y_arg: i32,
    pub client_x_arg: i32,
    pub client_y_arg: i32,
    pub ctrl_key_arg: bool,
    pub alt_key_arg: bool,
    pub shift_key_arg: bool,
    pub meta_key_arg: bool,
    pub button_arg: i16,
    pub related_target_arg: Option<&'a EventTarget>,
}

impl MouseEvent {
    /// `new MouseEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MouseEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<MouseEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new MouseEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MouseEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &MouseEventInit,
    ) -> Result<MouseEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `MouseEvent.screenX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "screenX"))]
    pub fn screen_x(&self) -> i32 {
        match self.absent {}
    }

    /// `MouseEvent.screenY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "screenY"))]
    pub fn screen_y(&self) -> i32 {
        match self.absent {}
    }

    /// `MouseEvent.clientX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clientX"))]
    pub fn client_x(&self) -> i32 {
        match self.absent {}
    }

    /// `MouseEvent.clientY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clientY"))]
    pub fn client_y(&self) -> i32 {
        match self.absent {}
    }

    /// `MouseEvent.layerX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "layerX"))]
    pub fn layer_x(&self) -> i32 {
        match self.absent {}
    }

    /// `MouseEvent.layerY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "layerY"))]
    pub fn layer_y(&self) -> i32 {
        match self.absent {}
    }

    /// `MouseEvent.ctrlKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ctrlKey"))]
    pub fn ctrl_key(&self) -> bool {
        match self.absent {}
    }

    /// `MouseEvent.shiftKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shiftKey"))]
    pub fn shift_key(&self) -> bool {
        match self.absent {}
    }
}

impl MouseEvent {
    /// `MouseEvent.altKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "altKey"))]
    pub fn alt_key(&self) -> bool {
        match self.absent {}
    }

    /// `MouseEvent.metaKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "metaKey"))]
    pub fn meta_key(&self) -> bool {
        match self.absent {}
    }

    /// `MouseEvent.button`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "button"))]
    pub fn button(&self) -> i16 {
        match self.absent {}
    }

    /// `MouseEvent.buttons`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "buttons"))]
    pub fn buttons(&self) -> u16 {
        match self.absent {}
    }

    /// `MouseEvent.relatedTarget`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "relatedTarget"))]
    pub fn related_target(&self) -> Option<EventTarget> {
        match self.absent {}
    }

    /// `MouseEvent.getModifierState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getModifierState"))]
    pub fn get_modifier_state(&self, key_arg: &str) -> bool {
        let _ = key_arg;
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        type_arg: &str,
    ) {
        let _ = (feature, type_arg);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        type_arg: &str,
        bubbles_arg: bool,
    ) {
        let _ = (feature, type_arg, bubbles_arg);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        type_arg: &str,
        bubbles_arg: bool,
        cancelable_arg: bool,
    ) {
        let _ = (feature, type_arg, bubbles_arg, cancelable_arg);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        type_arg: &str,
        bubbles_arg: bool,
        cancelable_arg: bool,
        view_arg: Option<&Window>,
    ) {
        let _ = (feature, type_arg, bubbles_arg, cancelable_arg, view_arg);
        match self.absent {}
    }
}
