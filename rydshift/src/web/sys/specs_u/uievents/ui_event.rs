// What `uievents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `UIEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/UIEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "UIEvent"))]
pub struct UiEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for UiEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for UiEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UiEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UiEvent {}

impl Handle for UiEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UiEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "UIEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UiEvent {
    /// `new UIEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "UIEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<UiEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new UIEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "UIEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &UiEventInit,
    ) -> Result<UiEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `UIEvent.view`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "view"))]
    pub fn view(&self) -> Option<Window> {
        match self.absent {}
    }

    /// `UIEvent.detail`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "detail"))]
    pub fn detail(&self) -> i32 {
        match self.absent {}
    }

    /// `UIEvent.initUIEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.UIEvent.initUIEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initUIEvent"))]
    pub fn init_ui_event(&self, type_arg: &str) {
        let _ = type_arg;
        match self.absent {}
    }

    /// `UIEvent.initUIEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.UIEvent.initUIEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initUIEvent"))]
    pub fn init_ui_event_with_bubbles_arg(&self, type_arg: &str, bubbles_arg: bool) {
        let _ = (type_arg, bubbles_arg);
        match self.absent {}
    }

    /// `UIEvent.initUIEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.UIEvent.initUIEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initUIEvent"))]
    pub fn init_ui_event_with_bubbles_arg_and_cancelable_arg(
        &self,
        type_arg: &str,
        bubbles_arg: bool,
        cancelable_arg: bool,
    ) {
        let _ = (type_arg, bubbles_arg, cancelable_arg);
        match self.absent {}
    }

    /// `UIEvent.initUIEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.UIEvent.initUIEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initUIEvent"))]
    pub fn init_ui_event_with_bubbles_arg_and_cancelable_arg_and_view_arg(
        &self,
        type_arg: &str,
        bubbles_arg: bool,
        cancelable_arg: bool,
        view_arg: Option<&Window>,
    ) {
        let _ = (type_arg, bubbles_arg, cancelable_arg, view_arg);
        match self.absent {}
    }

    /// `UIEvent.initUIEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.UIEvent.initUIEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initUIEvent"))]
    pub fn init_ui_event_with_bubbles_arg_and_cancelable_arg_and_view_arg_and_detail_arg(
        &self,
        type_arg: &str,
        bubbles_arg: bool,
        cancelable_arg: bool,
        view_arg: Option<&Window>,
        detail_arg: i32,
    ) {
        let _ = (type_arg, bubbles_arg, cancelable_arg, view_arg, detail_arg);
        match self.absent {}
    }

    /// `UIEvent.which`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.UIEvent.which`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "which"))]
    pub fn which(&self, feature: crate::web::sys::features::UiEventWhich) -> u32 {
        let _ = feature;
        match self.absent {}
    }
}

/// `FocusEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/FocusEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FocusEvent"))]
pub struct FocusEvent {
    pub(in crate::web::sys) parent: UiEvent,
}

impl std::ops::Deref for FocusEvent {
    type Target = UiEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &UiEvent {
        &self.parent
    }
}

impl Clone for FocusEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FocusEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FocusEvent {}

impl Handle for FocusEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FocusEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FocusEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
