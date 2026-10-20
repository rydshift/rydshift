// What `orientation-event` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DeviceMotionEvent {
    /// `new DeviceMotionEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DeviceMotionEvent.DeviceMotionEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "DeviceMotionEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<DeviceMotionEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new DeviceMotionEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DeviceMotionEvent.DeviceMotionEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "DeviceMotionEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &DeviceMotionEventInit,
    ) -> Result<DeviceMotionEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `DeviceMotionEvent.acceleration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "acceleration"))]
    pub fn acceleration(&self) -> JsValue {
        match self.absent {}
    }

    /// `DeviceMotionEvent.accelerationIncludingGravity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "accelerationIncludingGravity"))]
    pub fn acceleration_including_gravity(&self) -> JsValue {
        match self.absent {}
    }

    /// `DeviceMotionEvent.rotationRate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "rotationRate"))]
    pub fn rotation_rate(&self) -> JsValue {
        match self.absent {}
    }

    /// `DeviceMotionEvent.interval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "interval"))]
    pub fn interval(&self) -> f64 {
        match self.absent {}
    }

    /// `DeviceMotionEvent.requestPermission`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEvent.requestPermission_static`).
    #[cfg_attr(
        rydshift,
        rydshift::host(static_method = "DeviceMotionEvent.requestPermission", throws, promise)
    )]
    pub fn request_permission(
        scope: &Window,
        feature: crate::features::DeviceMotionEventRequestPermission,
    ) -> Promised<Result<PermissionState, JsError>> {
        let _ = feature;
        match scope.absent {}
    }
}

impl Window {
    /// `Window.ondeviceorientation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ondeviceorientation"))]
    pub fn ondeviceorientation(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.ondeviceorientation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ondeviceorientation"))]
    pub fn set_ondeviceorientation(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.ondeviceorientationabsolute`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.deviceorientationabsolute_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ondeviceorientationabsolute"))]
    pub fn ondeviceorientationabsolute(
        &self,
        feature: crate::features::WindowOndeviceorientationabsolute,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.ondeviceorientationabsolute`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.deviceorientationabsolute_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ondeviceorientationabsolute"))]
    pub fn set_ondeviceorientationabsolute(
        &self,
        feature: crate::features::WindowOndeviceorientationabsolute,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.ondevicemotion`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ondevicemotion"))]
    pub fn ondevicemotion(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.ondevicemotion`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ondevicemotion"))]
    pub fn set_ondevicemotion(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// The dictionary `DeviceOrientationEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct DeviceOrientationEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "alpha"))]
    pub alpha: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "beta"))]
    pub beta: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "gamma"))]
    pub gamma: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "absolute"))]
    pub absolute: Option<bool>,
}

/// The dictionary `DeviceMotionEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct DeviceMotionEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "acceleration"))]
    pub acceleration: Option<DeviceMotionEventAccelerationInit>,
    #[cfg_attr(rydshift, rydshift::host(member = "accelerationIncludingGravity"))]
    pub acceleration_including_gravity: Option<DeviceMotionEventAccelerationInit>,
    #[cfg_attr(rydshift, rydshift::host(member = "rotationRate"))]
    pub rotation_rate: Option<DeviceMotionEventRotationRateInit>,
    #[cfg_attr(rydshift, rydshift::host(member = "interval"))]
    pub interval: Option<f64>,
}

/// The dictionary `DeviceMotionEventAccelerationInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct DeviceMotionEventAccelerationInit {
    #[cfg_attr(rydshift, rydshift::host(member = "x"))]
    pub x: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "y"))]
    pub y: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "z"))]
    pub z: Option<Option<f64>>,
}

/// The dictionary `DeviceMotionEventRotationRateInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct DeviceMotionEventRotationRateInit {
    #[cfg_attr(rydshift, rydshift::host(member = "alpha"))]
    pub alpha: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "beta"))]
    pub beta: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "gamma"))]
    pub gamma: Option<Option<f64>>,
}
