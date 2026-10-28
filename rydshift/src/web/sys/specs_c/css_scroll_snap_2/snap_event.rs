// What `css-scroll-snap-2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SnapEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/SnapEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.SnapEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SnapEvent"))]
pub struct SnapEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for SnapEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for SnapEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SnapEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SnapEvent {}

impl Handle for SnapEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SnapEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SnapEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SnapEvent {
    /// `SnapEvent.snapTargetBlock`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SnapEvent.snapTargetBlock`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "snapTargetBlock"))]
    pub fn snap_target_block(&self) -> Option<Node> {
        match self.absent {}
    }

    /// `SnapEvent.snapTargetInline`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SnapEvent.snapTargetInline`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "snapTargetInline"))]
    pub fn snap_target_inline(&self) -> Option<Node> {
        match self.absent {}
    }
}
