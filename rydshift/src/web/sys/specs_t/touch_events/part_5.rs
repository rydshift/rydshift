// What `touch-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Touch {
    /// `new Touch(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.Touch`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Touch", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::Touch,
        touch_init_dict: &TouchInit,
    ) -> Result<Touch, JsError> {
        let _ = (feature, touch_init_dict);
        match scope.absent {}
    }

    /// `Touch.identifier`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.identifier`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "identifier"))]
    pub fn identifier(&self, feature: crate::web::sys::features::TouchIdentifier) -> i32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.target`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.target`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(&self, feature: crate::web::sys::features::TouchTarget) -> EventTarget {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.screenX`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.screenX`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "screenX"))]
    pub fn screen_x(&self, feature: crate::web::sys::features::TouchScreenX) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.screenY`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.screenY`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "screenY"))]
    pub fn screen_y(&self, feature: crate::web::sys::features::TouchScreenY) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.clientX`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.clientX`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clientX"))]
    pub fn client_x(&self, feature: crate::web::sys::features::TouchClientX) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.clientY`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.clientY`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clientY"))]
    pub fn client_y(&self, feature: crate::web::sys::features::TouchClientY) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.pageX`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.pageX`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pageX"))]
    pub fn page_x(&self, feature: crate::web::sys::features::TouchPageX) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.pageY`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.pageY`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pageY"))]
    pub fn page_y(&self, feature: crate::web::sys::features::TouchPageY) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.radiusX`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.radiusX`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "radiusX"))]
    pub fn radius_x(&self, feature: crate::web::sys::features::TouchRadiusX) -> f32 {
        let _ = feature;
        match self.absent {}
    }
}

impl Touch {
    /// `Touch.radiusY`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.radiusY`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "radiusY"))]
    pub fn radius_y(&self, feature: crate::web::sys::features::TouchRadiusY) -> f32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.rotationAngle`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.rotationAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rotationAngle"))]
    pub fn rotation_angle(&self, feature: crate::web::sys::features::TouchRotationAngle) -> f32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.force`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.force`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "force"))]
    pub fn force(&self, feature: crate::web::sys::features::TouchForce) -> f32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.altitudeAngle`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.Touch.altitudeAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "altitudeAngle"))]
    pub fn altitude_angle(&self, feature: crate::web::sys::features::TouchAltitudeAngle) -> f32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.azimuthAngle`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.Touch.azimuthAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "azimuthAngle"))]
    pub fn azimuth_angle(&self, feature: crate::web::sys::features::TouchAzimuthAngle) -> f32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.touchType`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.Touch.touchType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "touchType"))]
    pub fn touch_type(&self, feature: crate::web::sys::features::TouchTouchType) -> TouchType {
        let _ = feature;
        match self.absent {}
    }
}
