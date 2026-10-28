// What `pointerevents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MouseEvent {
    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        type_arg: &str,
        bubbles_arg: bool,
        cancelable_arg: bool,
        view_arg: Option<&Window>,
        detail_arg: i32,
    ) {
        let _ = (
            feature,
            type_arg,
            bubbles_arg,
            cancelable_arg,
            view_arg,
            detail_arg,
        );
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        arguments: MouseEventInitMouseEventArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        arguments: MouseEventInitMouseEventScreenYArgArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        arguments: MouseEventInitMouseEventScreenYArgClientXArgArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        arguments: MouseEventInitMouseEventScreenYArgClientXArgClientYArgArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        arguments: MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg_and_alt_key_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        arguments: MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgAltKeyArgArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg_and_alt_key_arg_and_shift_key_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        arguments: MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgAltKeyArgShiftKeyArgArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg_and_alt_key_arg_and_shift_key_arg_and_meta_key_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        arguments: MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgAltKeyArgShiftKeyArgMetaKeyArgArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg_and_alt_key_arg_and_shift_key_arg_and_meta_key_arg_and_button_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        arguments: MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgAltKeyArgShiftKeyArgMetaKeyArgButtonArgArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }
}

impl MouseEvent {
    /// `MouseEvent.initMouseEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMouseEvent"))]
    pub fn init_mouse_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg_and_screen_x_arg_and_screen_y_arg_and_client_x_arg_and_client_y_arg_and_ctrl_key_arg_and_alt_key_arg_and_shift_key_arg_and_meta_key_arg_and_button_arg_and_related_target_arg(
        &self,
        feature: crate::web::sys::features::MouseEventInitMouseEvent,
        arguments: MouseEventInitMouseEventScreenYArgClientXArgClientYArgCtrlKeyArgAltKeyArgShiftKeyArgMetaKeyArgButtonArgRelatedTargetArgArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }
}
