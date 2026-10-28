// What `touch-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TouchList`: [MDN](https://developer.mozilla.org/docs/Web/API/TouchList).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchList`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TouchList"))]
pub struct TouchList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TouchList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TouchList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TouchList {}

impl Handle for TouchList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TouchList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TouchList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TouchList {
    /// `TouchList.length`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchList.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `TouchList.item`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchList.item`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> JsValue {
        let _ = index;
        match self.absent {}
    }
}

/// `TouchEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/TouchEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TouchEvent"))]
pub struct TouchEvent {
    pub(in crate::web::sys) parent: UiEvent,
}

impl std::ops::Deref for TouchEvent {
    type Target = UiEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &UiEvent {
        &self.parent
    }
}

impl Clone for TouchEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TouchEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TouchEvent {}

impl Handle for TouchEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TouchEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TouchEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
