// What `geolocation` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.geolocation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "geolocation", throws))]
    pub fn geolocation(&self) -> Result<Geolocation, JsError> {
        match self.absent {}
    }
}

/// `Geolocation`: [MDN](https://developer.mozilla.org/docs/Web/API/Geolocation).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "Geolocation"))]
pub struct Geolocation {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Geolocation {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Geolocation {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Geolocation {}

impl Handle for Geolocation {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Geolocation {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Geolocation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Geolocation {
    /// `Geolocation.getCurrentPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getCurrentPosition"))]
    pub fn get_current_position(&self, success_callback: &JsFunction) {
        let _ = success_callback;
        match self.absent {}
    }

    /// `Geolocation.getCurrentPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getCurrentPosition"))]
    pub fn get_current_position_with_error_callback(
        &self,
        success_callback: &JsFunction,
        error_callback: Option<&JsFunction>,
    ) {
        let _ = (success_callback, error_callback);
        match self.absent {}
    }

    /// `Geolocation.getCurrentPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getCurrentPosition"))]
    pub fn get_current_position_with_error_callback_and_options(
        &self,
        success_callback: &JsFunction,
        error_callback: Option<&JsFunction>,
        options: &PositionOptions,
    ) {
        let _ = (success_callback, error_callback, options);
        match self.absent {}
    }

    /// `Geolocation.watchPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "watchPosition"))]
    pub fn watch_position(&self, success_callback: &JsFunction) -> i32 {
        let _ = success_callback;
        match self.absent {}
    }

    /// `Geolocation.watchPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "watchPosition"))]
    pub fn watch_position_with_error_callback(
        &self,
        success_callback: &JsFunction,
        error_callback: Option<&JsFunction>,
    ) -> i32 {
        let _ = (success_callback, error_callback);
        match self.absent {}
    }

    /// `Geolocation.watchPosition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "watchPosition"))]
    pub fn watch_position_with_error_callback_and_options(
        &self,
        success_callback: &JsFunction,
        error_callback: Option<&JsFunction>,
        options: &PositionOptions,
    ) -> i32 {
        let _ = (success_callback, error_callback, options);
        match self.absent {}
    }

    /// `Geolocation.clearWatch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "clearWatch"))]
    pub fn clear_watch(&self, watch_id: i32) {
        let _ = watch_id;
        match self.absent {}
    }
}

/// `GeolocationPosition`: [MDN](https://developer.mozilla.org/docs/Web/API/GeolocationPosition).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "GeolocationPosition"))]
pub struct GeolocationPosition {
    pub(in crate::sys) absent: Absent,
}

impl Clone for GeolocationPosition {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GeolocationPosition {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GeolocationPosition {}

impl Handle for GeolocationPosition {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GeolocationPosition {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GeolocationPosition"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GeolocationPosition {
    /// `GeolocationPosition.coords`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "coords"))]
    pub fn coords(&self) -> GeolocationCoordinates {
        match self.absent {}
    }

    /// `GeolocationPosition.timestamp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "timestamp"))]
    pub fn timestamp(&self) -> u64 {
        match self.absent {}
    }

    /// `GeolocationPosition.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GeolocationPosition.toJSON`).
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self, feature: crate::features::GeolocationPositionToJson) -> JsValue {
        let _ = feature;
        match self.absent {}
    }
}
