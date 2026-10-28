// What `picture-in-picture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PictureInPictureWindow`: [MDN](https://developer.mozilla.org/docs/Web/API/PictureInPictureWindow).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PictureInPictureWindow"))]
pub struct PictureInPictureWindow {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for PictureInPictureWindow {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for PictureInPictureWindow {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PictureInPictureWindow {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PictureInPictureWindow {}

impl Handle for PictureInPictureWindow {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PictureInPictureWindow {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PictureInPictureWindow"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PictureInPictureWindow {
    /// `PictureInPictureWindow.width`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> i32 {
        match self.absent {}
    }

    /// `PictureInPictureWindow.height`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> i32 {
        match self.absent {}
    }

    /// `PictureInPictureWindow.onresize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow.resize_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onresize"))]
    pub fn onresize(&self) -> JsValue {
        match self.absent {}
    }

    /// `PictureInPictureWindow.onresize`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow.resize_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onresize"))]
    pub fn set_onresize(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `PictureInPictureEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PictureInPictureEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PictureInPictureEvent"))]
pub struct PictureInPictureEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for PictureInPictureEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PictureInPictureEvent {}

impl Handle for PictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PictureInPictureEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PictureInPictureEvent {
    /// `new PictureInPictureEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureEvent.PictureInPictureEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PictureInPictureEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::PictureInPictureEvent,
        type_: &str,
        event_init_dict: &PictureInPictureEventInit,
    ) -> Result<PictureInPictureEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PictureInPictureEvent.pictureInPictureWindow`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureEvent.pictureInPictureWindow`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pictureInPictureWindow"))]
    pub fn picture_in_picture_window(&self) -> PictureInPictureWindow {
        match self.absent {}
    }
}

/// The dictionary `PictureInPictureEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PictureInPictureEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pictureInPictureWindow"))]
    pub picture_in_picture_window: PictureInPictureWindow,
}
