// What `css-viewport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Viewport`: [MDN](https://developer.mozilla.org/docs/Web/API/Viewport).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Viewport`).
#[cfg_attr(rydshift, rydshift::host(interface = "Viewport"))]
pub struct Viewport {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Viewport {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Viewport {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Viewport {}

impl Handle for Viewport {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Viewport {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Viewport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Viewport {
    /// `Viewport.segments`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Viewport.segments`).
    #[cfg_attr(rydshift, rydshift::host(getter = "segments"))]
    pub fn segments(&self) -> Option<Vec<DomRect>> {
        match self.absent {}
    }
}

impl Window {
    /// `Window.viewport`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.viewport`).
    #[cfg_attr(rydshift, rydshift::host(getter = "viewport"))]
    pub fn viewport(&self, feature: crate::features::WindowViewport) -> Viewport {
        let _ = feature;
        match self.absent {}
    }
}
