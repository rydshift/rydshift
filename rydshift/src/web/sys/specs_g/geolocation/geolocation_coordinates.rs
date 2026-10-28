// What `geolocation` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GeolocationCoordinates`: [MDN](https://developer.mozilla.org/docs/Web/API/GeolocationCoordinates).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GeolocationCoordinates"))]
pub struct GeolocationCoordinates {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GeolocationCoordinates {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GeolocationCoordinates {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GeolocationCoordinates {}

impl Handle for GeolocationCoordinates {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GeolocationCoordinates {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GeolocationCoordinates"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GeolocationCoordinates {
    /// `GeolocationCoordinates.accuracy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "accuracy"))]
    pub fn accuracy(&self) -> f64 {
        match self.absent {}
    }

    /// `GeolocationCoordinates.latitude`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "latitude"))]
    pub fn latitude(&self) -> f64 {
        match self.absent {}
    }

    /// `GeolocationCoordinates.longitude`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "longitude"))]
    pub fn longitude(&self) -> f64 {
        match self.absent {}
    }

    /// `GeolocationCoordinates.altitude`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "altitude"))]
    pub fn altitude(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `GeolocationCoordinates.altitudeAccuracy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "altitudeAccuracy"))]
    pub fn altitude_accuracy(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `GeolocationCoordinates.heading`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "heading"))]
    pub fn heading(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `GeolocationCoordinates.speed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "speed"))]
    pub fn speed(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `GeolocationCoordinates.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GeolocationCoordinates.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(
        &self,
        feature: crate::web::sys::features::GeolocationCoordinatesToJson,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }
}

/// `GeolocationPositionError`: [MDN](https://developer.mozilla.org/docs/Web/API/GeolocationPositionError).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GeolocationPositionError"))]
pub struct GeolocationPositionError {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GeolocationPositionError {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GeolocationPositionError {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GeolocationPositionError {}

impl Handle for GeolocationPositionError {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GeolocationPositionError {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GeolocationPositionError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GeolocationPositionError {
    /// `GeolocationPositionError.code`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "code"))]
    pub fn code(&self) -> u16 {
        match self.absent {}
    }

    /// `GeolocationPositionError.message`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message"))]
    pub fn message(&self) -> String {
        match self.absent {}
    }
}

impl GeolocationPositionError {
    /// `GeolocationPositionError.PERMISSION_DENIED`.
    pub const PERMISSION_DENIED: u16 = 1;

    /// `GeolocationPositionError.POSITION_UNAVAILABLE`.
    pub const POSITION_UNAVAILABLE: u16 = 2;

    /// `GeolocationPositionError.TIMEOUT`.
    pub const TIMEOUT: u16 = 3;
}

impl Navigator {
    /// `Navigator.geolocation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "geolocation", throws))]
    pub fn geolocation(&self) -> Result<Geolocation, JsError> {
        match self.absent {}
    }
}

/// The dictionary `PositionOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PositionOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "enableHighAccuracy"))]
    pub enable_high_accuracy: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "timeout"))]
    pub timeout: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "maximumAge"))]
    pub maximum_age: Option<u32>,
}
