// What `touch-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TouchEvent {
    /// `new TouchEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.TouchEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "TouchEvent", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::features::TouchEvent,
        type_: &str,
    ) -> Result<TouchEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new TouchEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.TouchEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "TouchEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::features::TouchEvent,
        type_: &str,
        event_init_dict: &TouchEventInit,
    ) -> Result<TouchEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `TouchEvent.touches`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.touches`).
    #[cfg_attr(rydshift, rydshift::host(getter = "touches"))]
    pub fn touches(&self) -> JsValue {
        match self.absent {}
    }

    /// `TouchEvent.targetTouches`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.targetTouches`).
    #[cfg_attr(rydshift, rydshift::host(getter = "targetTouches"))]
    pub fn target_touches(&self) -> JsValue {
        match self.absent {}
    }

    /// `TouchEvent.changedTouches`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.changedTouches`).
    #[cfg_attr(rydshift, rydshift::host(getter = "changedTouches"))]
    pub fn changed_touches(&self) -> JsValue {
        match self.absent {}
    }

    /// `TouchEvent.altKey`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.altKey`).
    #[cfg_attr(rydshift, rydshift::host(getter = "altKey"))]
    pub fn alt_key(&self) -> bool {
        match self.absent {}
    }

    /// `TouchEvent.metaKey`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.metaKey`).
    #[cfg_attr(rydshift, rydshift::host(getter = "metaKey"))]
    pub fn meta_key(&self) -> bool {
        match self.absent {}
    }

    /// `TouchEvent.ctrlKey`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.ctrlKey`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ctrlKey"))]
    pub fn ctrl_key(&self) -> bool {
        match self.absent {}
    }

    /// `TouchEvent.shiftKey`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.shiftKey`).
    #[cfg_attr(rydshift, rydshift::host(getter = "shiftKey"))]
    pub fn shift_key(&self) -> bool {
        match self.absent {}
    }
}
