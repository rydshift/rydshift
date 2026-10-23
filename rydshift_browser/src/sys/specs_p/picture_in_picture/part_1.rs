// What `picture-in-picture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PictureInPictureWindow {
    /// `PictureInPictureWindow.width`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow.width`).
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> i32 {
        match self.absent {}
    }

    /// `PictureInPictureWindow.height`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow.height`).
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> i32 {
        match self.absent {}
    }

    /// `PictureInPictureWindow.onresize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow.resize_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onresize"))]
    pub fn onresize(&self) -> JsValue {
        match self.absent {}
    }

    /// `PictureInPictureWindow.onresize`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow.resize_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onresize"))]
    pub fn set_onresize(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `PictureInPictureEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PictureInPictureEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "PictureInPictureEvent"))]
pub struct PictureInPictureEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for PictureInPictureEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PictureInPictureEvent {}

impl Handle for PictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PictureInPictureEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PictureInPictureEvent {
    /// `new PictureInPictureEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureEvent.PictureInPictureEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "PictureInPictureEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::features::PictureInPictureEvent,
        type_: &str,
        event_init_dict: &PictureInPictureEventInit,
    ) -> Result<PictureInPictureEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PictureInPictureEvent.pictureInPictureWindow`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureEvent.pictureInPictureWindow`).
    #[cfg_attr(rydshift, rydshift::host(getter = "pictureInPictureWindow"))]
    pub fn picture_in_picture_window(&self) -> PictureInPictureWindow {
        match self.absent {}
    }
}

/// The dictionary `PictureInPictureEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PictureInPictureEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "pictureInPictureWindow"))]
    pub picture_in_picture_window: PictureInPictureWindow,
}
