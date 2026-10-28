// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `DeviceOrientationEvent.absolute`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceOrientationEvent.absolute`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceOrientationEventAbsolute {
    _detected: (),
}

impl DeviceOrientationEventAbsolute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "DeviceOrientationEvent.absolute")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceOrientationEvent.requestPermission`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DeviceOrientationEvent.requestPermission_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceOrientationEventRequestPermission {
    _detected: (),
}

impl DeviceOrientationEventRequestPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_static = "DeviceOrientationEvent.requestPermission")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceMotionEventAcceleration`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventAcceleration`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceMotionEventAcceleration {
    _detected: (),
}

impl DeviceMotionEventAcceleration {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "DeviceMotionEventAcceleration")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceMotionEventRotationRate`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventRotationRate`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceMotionEventRotationRate {
    _detected: (),
}

impl DeviceMotionEventRotationRate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "DeviceMotionEventRotationRate")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceMotionEvent.requestPermission`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEvent.requestPermission_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceMotionEventRequestPermission {
    _detected: (),
}

impl DeviceMotionEventRequestPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_static = "DeviceMotionEvent.requestPermission")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.OrientationSensor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OrientationSensor {
    _detected: (),
}

impl OrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "OrientationSensor"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AbsoluteOrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AbsoluteOrientationSensor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AbsoluteOrientationSensor {
    _detected: (),
}

impl AbsoluteOrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "AbsoluteOrientationSensor")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RelativeOrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RelativeOrientationSensor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RelativeOrientationSensor {
    _detected: (),
}

impl RelativeOrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "RelativeOrientationSensor")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformancePaintTiming.paintTime`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformancePaintTiming.paintTime`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformancePaintTimingPaintTime {
    _detected: (),
}

impl PerformancePaintTimingPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformancePaintTiming.paintTime")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformancePaintTiming.presentationTime`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformancePaintTiming.presentationTime`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformancePaintTimingPresentationTime {
    _detected: (),
}

impl PerformancePaintTimingPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformancePaintTiming.presentationTime")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequest {
    _detected: (),
}

impl PaymentRequest {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PaymentRequest"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
