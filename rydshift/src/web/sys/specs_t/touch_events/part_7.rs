// What `touch-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TouchEvent {
    /// `new TouchEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.TouchEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TouchEvent", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::TouchEvent,
        type_: &str,
    ) -> Result<TouchEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new TouchEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.TouchEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TouchEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::web::sys::features::TouchEvent,
        type_: &str,
        event_init_dict: &TouchEventInit,
    ) -> Result<TouchEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `TouchEvent.touches`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.touches`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "touches"))]
    pub fn touches(&self) -> JsValue {
        match self.absent {}
    }

    /// `TouchEvent.targetTouches`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.targetTouches`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "targetTouches"))]
    pub fn target_touches(&self) -> JsValue {
        match self.absent {}
    }

    /// `TouchEvent.changedTouches`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.changedTouches`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "changedTouches"))]
    pub fn changed_touches(&self) -> JsValue {
        match self.absent {}
    }

    /// `TouchEvent.altKey`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.altKey`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "altKey"))]
    pub fn alt_key(&self) -> bool {
        match self.absent {}
    }

    /// `TouchEvent.metaKey`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.metaKey`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "metaKey"))]
    pub fn meta_key(&self) -> bool {
        match self.absent {}
    }

    /// `TouchEvent.ctrlKey`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.ctrlKey`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ctrlKey"))]
    pub fn ctrl_key(&self) -> bool {
        match self.absent {}
    }

    /// `TouchEvent.shiftKey`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent.shiftKey`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shiftKey"))]
    pub fn shift_key(&self) -> bool {
        match self.absent {}
    }
}

/// The dictionary `TouchInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct TouchInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "identifier"))]
    pub identifier: i32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "target"))]
    pub target: EventTarget,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clientX"))]
    pub client_x: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clientY"))]
    pub client_y: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "screenX"))]
    pub screen_x: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "screenY"))]
    pub screen_y: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pageX"))]
    pub page_x: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pageY"))]
    pub page_y: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "radiusX"))]
    pub radius_x: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "radiusY"))]
    pub radius_y: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rotationAngle"))]
    pub rotation_angle: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "force"))]
    pub force: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "altitudeAngle"))]
    pub altitude_angle: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "azimuthAngle"))]
    pub azimuth_angle: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "touchType"))]
    pub touch_type: Option<TouchType>,
}

/// The enumeration `TouchType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TouchType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "direct"))]
    Direct,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "stylus"))]
    Stylus,
}

/// The dictionary `TouchEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TouchEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "view"))]
    pub view: Option<Option<Window>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "detail"))]
    pub detail: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sourceCapabilities"))]
    pub source_capabilities: Option<Option<InputDeviceCapabilities>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "which"))]
    pub which: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ctrlKey"))]
    pub ctrl_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shiftKey"))]
    pub shift_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "altKey"))]
    pub alt_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "metaKey"))]
    pub meta_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierAltGraph"))]
    pub modifier_alt_graph: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierCapsLock"))]
    pub modifier_caps_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierFn"))]
    pub modifier_fn: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierFnLock"))]
    pub modifier_fn_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierHyper"))]
    pub modifier_hyper: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierNumLock"))]
    pub modifier_num_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierScrollLock"))]
    pub modifier_scroll_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierSuper"))]
    pub modifier_super: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierSymbol"))]
    pub modifier_symbol: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierSymbolLock"))]
    pub modifier_symbol_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "touches"))]
    pub touches: Option<Vec<Touch>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "targetTouches"))]
    pub target_touches: Option<Vec<Touch>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "changedTouches"))]
    pub changed_touches: Option<Vec<Touch>>,
}
