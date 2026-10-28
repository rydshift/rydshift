// What `pointerevents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MouseEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/MouseEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MouseEvent"))]
pub struct MouseEvent {
    pub(in crate::web::sys) parent: UiEvent,
}

impl std::ops::Deref for MouseEvent {
    type Target = UiEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &UiEvent {
        &self.parent
    }
}

impl Clone for MouseEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MouseEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MouseEvent {}

impl Handle for MouseEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MouseEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MouseEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// The arguments of `MouseEvent::init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct MouseEventInitMouseEventArguments<'a> {
    pub type_arg: &'a str,
    pub bubbles_arg: bool,
    pub cancelable_arg: bool,
    pub view_arg: Option<&'a Window>,
    pub detail_arg: i32,
    pub screen_x_arg: i32,
}

/// The arguments of `MouseEvent::init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct MouseEventInitMouseEventScreenYArgArguments<'a> {
    pub type_arg: &'a str,
    pub bubbles_arg: bool,
    pub cancelable_arg: bool,
    pub view_arg: Option<&'a Window>,
    pub detail_arg: i32,
    pub screen_x_arg: i32,
    pub screen_y_arg: i32,
}

/// The arguments of `MouseEvent::init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct MouseEventInitMouseEventScreenYArgClientXArgArguments<'a> {
    pub type_arg: &'a str,
    pub bubbles_arg: bool,
    pub cancelable_arg: bool,
    pub view_arg: Option<&'a Window>,
    pub detail_arg: i32,
    pub screen_x_arg: i32,
    pub screen_y_arg: i32,
    pub client_x_arg: i32,
}

/// The arguments of `MouseEvent::init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct MouseEventInitMouseEventScreenYArgClientXArgClientYArgArguments<'a> {
    pub type_arg: &'a str,
    pub bubbles_arg: bool,
    pub cancelable_arg: bool,
    pub view_arg: Option<&'a Window>,
    pub detail_arg: i32,
    pub screen_x_arg: i32,
    pub screen_y_arg: i32,
    pub client_x_arg: i32,
    pub client_y_arg: i32,
}

/// The arguments of `MouseEvent::init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgArguments<'a> {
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
}

/// The arguments of `MouseEvent::init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg_and_alt_key_arg`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgAltKeyArgArguments<'a> {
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
}

/// The arguments of `MouseEvent::init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg_and_alt_key_arg_and_shift_key_arg`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgAltKeyArgShiftKeyArgArguments<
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
}

/// The arguments of `MouseEvent::init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg_and_alt_key_arg_and_shift_key_arg_and_meta_key_arg`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgAltKeyArgShiftKeyArgMetaKeyArgArguments<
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
}

/// The arguments of `MouseEvent::init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg_and_alt_key_arg_and_shift_key_arg_and_meta_key_arg_and_button_arg`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgAltKeyArgShiftKeyArgMetaKeyArgButtonArgArguments<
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
}
