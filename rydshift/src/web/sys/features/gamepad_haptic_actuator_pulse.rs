// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `GamepadHapticActuator.pulse`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadHapticActuator.pulse`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorPulse {
    _detected: (),
}

impl GamepadHapticActuatorPulse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GamepadHapticActuator.pulse")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Sensor {
    _detected: (),
}

impl Sensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Sensor"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SensorErrorEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SensorErrorEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SensorErrorEvent {
    _detected: (),
}

impl SensorErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "SensorErrorEvent"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GeolocationPosition.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GeolocationPosition.toJSON`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GeolocationPositionToJson {
    _detected: (),
}

impl GeolocationPositionToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GeolocationPosition.toJSON")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GeolocationCoordinates.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GeolocationCoordinates.toJSON`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GeolocationCoordinatesToJson {
    _detected: (),
}

impl GeolocationCoordinatesToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GeolocationCoordinates.toJSON")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLGeolocationElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlGeolocationElement {
    _detected: (),
}

impl HtmlGeolocationElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "HTMLGeolocationElement"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DOMMatrixReadOnly.scaleNonUniform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DOMMatrixReadOnly.scaleNonUniform`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DomMatrixReadOnlyScaleNonUniform {
    _detected: (),
}

impl DomMatrixReadOnlyScaleNonUniform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "DOMMatrixReadOnly.scaleNonUniform")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Gyroscope`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Gyroscope {
    _detected: (),
}

impl Gyroscope {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Gyroscope"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HID`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HID`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Hid {
    _detected: (),
}

impl Hid {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "HID"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HIDDevice`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HidDevice {
    _detected: (),
}

impl HidDevice {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "HIDDevice"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HIDDevice.forget`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.forget`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HidDeviceForget {
    _detected: (),
}

impl HidDeviceForget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "HIDDevice.forget"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HIDConnectionEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HIDConnectionEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HidConnectionEvent {
    _detected: (),
}

impl HidConnectionEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "HIDConnectionEvent"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
