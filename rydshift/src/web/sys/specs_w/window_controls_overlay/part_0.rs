// What `window-controls-overlay` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.windowControlsOverlay`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.windowControlsOverlay`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "windowControlsOverlay"))]
    pub fn window_controls_overlay(
        &self,
        feature: crate::web::sys::features::NavigatorWindowControlsOverlay,
    ) -> WindowControlsOverlay {
        let _ = feature;
        match self.absent {}
    }
}

/// `WindowControlsOverlay`: [MDN](https://developer.mozilla.org/docs/Web/API/WindowControlsOverlay).
/// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlay`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WindowControlsOverlay"))]
pub struct WindowControlsOverlay {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for WindowControlsOverlay {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for WindowControlsOverlay {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WindowControlsOverlay {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WindowControlsOverlay {}

impl Handle for WindowControlsOverlay {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WindowControlsOverlay {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WindowControlsOverlay"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WindowControlsOverlay {
    /// `WindowControlsOverlay.visible`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlay.visible`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "visible"))]
    pub fn visible(&self) -> bool {
        match self.absent {}
    }

    /// `WindowControlsOverlay.getTitlebarAreaRect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlay.getTitlebarAreaRect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTitlebarAreaRect"))]
    pub fn get_titlebar_area_rect(&self) -> DomRect {
        match self.absent {}
    }

    /// `WindowControlsOverlay.ongeometrychange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlay.geometrychange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongeometrychange"))]
    pub fn ongeometrychange(&self) -> JsValue {
        match self.absent {}
    }

    /// `WindowControlsOverlay.ongeometrychange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlay.geometrychange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongeometrychange"))]
    pub fn set_ongeometrychange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `WindowControlsOverlayGeometryChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/WindowControlsOverlayGeometryChangeEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlayGeometryChangeEvent`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WindowControlsOverlayGeometryChangeEvent")
)]
pub struct WindowControlsOverlayGeometryChangeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for WindowControlsOverlayGeometryChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for WindowControlsOverlayGeometryChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WindowControlsOverlayGeometryChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WindowControlsOverlayGeometryChangeEvent {}

impl Handle for WindowControlsOverlayGeometryChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WindowControlsOverlayGeometryChangeEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "WindowControlsOverlayGeometryChangeEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WindowControlsOverlayGeometryChangeEvent {
    /// `new WindowControlsOverlayGeometryChangeEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlayGeometryChangeEvent.WindowControlsOverlayGeometryChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "WindowControlsOverlayGeometryChangeEvent")
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::WindowControlsOverlayGeometryChangeEvent,
        type_: &str,
        event_init_dict: &WindowControlsOverlayGeometryChangeEventInit,
    ) -> WindowControlsOverlayGeometryChangeEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `WindowControlsOverlayGeometryChangeEvent.titlebarAreaRect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlayGeometryChangeEvent.titlebarAreaRect`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "titlebarAreaRect"))]
    pub fn titlebar_area_rect(&self) -> DomRect {
        match self.absent {}
    }

    /// `WindowControlsOverlayGeometryChangeEvent.visible`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlayGeometryChangeEvent.visible`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "visible"))]
    pub fn visible(&self) -> bool {
        match self.absent {}
    }
}

/// The dictionary `WindowControlsOverlayGeometryChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct WindowControlsOverlayGeometryChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "titlebarAreaRect"))]
    pub titlebar_area_rect: DomRect,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "visible"))]
    pub visible: Option<bool>,
}
