// What `pointerevents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WheelEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/WheelEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WheelEvent"))]
pub struct WheelEvent {
    pub(in crate::sys) parent: MouseEvent,
}

impl std::ops::Deref for WheelEvent {
    type Target = MouseEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &MouseEvent {
        &self.parent
    }
}

impl Clone for WheelEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WheelEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WheelEvent {}

impl Handle for WheelEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WheelEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WheelEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WheelEvent {
    /// `new WheelEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "WheelEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<WheelEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new WheelEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "WheelEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &WheelEventInit,
    ) -> Result<WheelEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `WheelEvent.deltaX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "deltaX"))]
    pub fn delta_x(&self) -> f64 {
        match self.absent {}
    }

    /// `WheelEvent.deltaY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "deltaY"))]
    pub fn delta_y(&self) -> f64 {
        match self.absent {}
    }

    /// `WheelEvent.deltaZ`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "deltaZ"))]
    pub fn delta_z(&self) -> f64 {
        match self.absent {}
    }

    /// `WheelEvent.deltaMode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "deltaMode"))]
    pub fn delta_mode(&self) -> u32 {
        match self.absent {}
    }

    /// `WheelEvent.momentum`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WheelEvent.momentum`).
    #[cfg_attr(rydshift, rydshift::host(getter = "momentum"))]
    pub fn momentum(&self, feature: crate::features::WheelEventMomentum) -> bool {
        let _ = feature;
        match self.absent {}
    }
}

impl WheelEvent {
    /// `WheelEvent.DOM_DELTA_PIXEL`.
    pub const DOM_DELTA_PIXEL: u32 = 0x00;

    /// `WheelEvent.DOM_DELTA_LINE`.
    pub const DOM_DELTA_LINE: u32 = 0x01;

    /// `WheelEvent.DOM_DELTA_PAGE`.
    pub const DOM_DELTA_PAGE: u32 = 0x02;
}

impl SvgElement {
    /// `SVGElement.onpointerover`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerover"))]
    pub fn onpointerover(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onpointerover`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerover"))]
    pub fn set_onpointerover(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onpointerenter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerenter"))]
    pub fn onpointerenter(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onpointerenter`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerenter"))]
    pub fn set_onpointerenter(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onpointerdown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerdown"))]
    pub fn onpointerdown(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onpointerdown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerdown"))]
    pub fn set_onpointerdown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onpointermove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointermove"))]
    pub fn onpointermove(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onpointermove`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointermove"))]
    pub fn set_onpointermove(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onpointerrawupdate`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.pointerrawupdate_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerrawupdate"))]
    pub fn onpointerrawupdate(
        &self,
        feature: crate::features::SvgElementOnpointerrawupdate,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.onpointerrawupdate`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.pointerrawupdate_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerrawupdate"))]
    pub fn set_onpointerrawupdate(
        &self,
        feature: crate::features::SvgElementOnpointerrawupdate,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
