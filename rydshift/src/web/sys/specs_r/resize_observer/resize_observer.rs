// What `resize-observer` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ResizeObserver`: [MDN](https://developer.mozilla.org/docs/Web/API/ResizeObserver).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ResizeObserver"))]
pub struct ResizeObserver {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ResizeObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ResizeObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ResizeObserver {}

impl Handle for ResizeObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ResizeObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ResizeObserver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ResizeObserver {
    /// `new ResizeObserver(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ResizeObserver"))]
    pub fn new(scope: &Window, callback: &JsFunction) -> ResizeObserver {
        let _ = callback;
        match scope.absent {}
    }

    /// `ResizeObserver.observe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "observe"))]
    pub fn observe(&self, target: &Element) {
        let _ = target;
        match self.absent {}
    }

    /// `ResizeObserver.observe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "observe"))]
    pub fn observe_with_options(&self, target: &Element, options: &ResizeObserverOptions) {
        let _ = (target, options);
        match self.absent {}
    }

    /// `ResizeObserver.unobserve`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unobserve"))]
    pub fn unobserve(&self, target: &Element) {
        let _ = target;
        match self.absent {}
    }

    /// `ResizeObserver.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect"))]
    pub fn disconnect(&self) {
        match self.absent {}
    }
}

/// `ResizeObserverEntry`: [MDN](https://developer.mozilla.org/docs/Web/API/ResizeObserverEntry).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ResizeObserverEntry"))]
pub struct ResizeObserverEntry {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ResizeObserverEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ResizeObserverEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ResizeObserverEntry {}

impl Handle for ResizeObserverEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ResizeObserverEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ResizeObserverEntry"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ResizeObserverEntry {
    /// `ResizeObserverEntry.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(&self) -> Element {
        match self.absent {}
    }

    /// `ResizeObserverEntry.contentRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "contentRect"))]
    pub fn content_rect(&self) -> DomRectReadOnly {
        match self.absent {}
    }

    /// `ResizeObserverEntry.borderBoxSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "borderBoxSize"))]
    pub fn border_box_size(&self) -> Vec<ResizeObserverSize> {
        match self.absent {}
    }

    /// `ResizeObserverEntry.contentBoxSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "contentBoxSize"))]
    pub fn content_box_size(&self) -> Vec<ResizeObserverSize> {
        match self.absent {}
    }

    /// `ResizeObserverEntry.devicePixelContentBoxSize`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ResizeObserverEntry.devicePixelContentBoxSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "devicePixelContentBoxSize"))]
    pub fn device_pixel_content_box_size(
        &self,
        feature: crate::web::sys::features::ResizeObserverEntryDevicePixelContentBoxSize,
    ) -> Vec<ResizeObserverSize> {
        let _ = feature;
        match self.absent {}
    }
}

/// `ResizeObserverSize`: [MDN](https://developer.mozilla.org/docs/Web/API/ResizeObserverSize).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ResizeObserverSize"))]
pub struct ResizeObserverSize {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ResizeObserverSize {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ResizeObserverSize {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ResizeObserverSize {}

impl Handle for ResizeObserverSize {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ResizeObserverSize {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ResizeObserverSize"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
