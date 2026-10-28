// What `accelerometer` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GravitySensor`: [MDN](https://developer.mozilla.org/docs/Web/API/GravitySensor).
/// Shipped by Blink, not by every engine (browser-compat-data `api.GravitySensor`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GravitySensor"))]
pub struct GravitySensor {
    pub(in crate::web::sys) parent: Accelerometer,
}

impl std::ops::Deref for GravitySensor {
    type Target = Accelerometer;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Accelerometer {
        &self.parent
    }
}

impl Clone for GravitySensor {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GravitySensor {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GravitySensor {}

impl Handle for GravitySensor {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GravitySensor {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GravitySensor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GravitySensor {
    /// `new GravitySensor(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GravitySensor.GravitySensor`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "GravitySensor"))]
    pub fn new(scope: &Window, feature: crate::web::sys::features::GravitySensor) -> GravitySensor {
        let _ = feature;
        match scope.absent {}
    }

    /// `new GravitySensor(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GravitySensor.GravitySensor`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "GravitySensor"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::web::sys::features::GravitySensor,
        options: &AccelerometerSensorOptions,
    ) -> GravitySensor {
        let _ = (feature, options);
        match scope.absent {}
    }
}

/// The dictionary `AccelerometerSensorOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AccelerometerSensorOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frequency"))]
    pub frequency: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "referenceFrame"))]
    pub reference_frame: Option<AccelerometerLocalCoordinateSystem>,
}

/// The enumeration `AccelerometerLocalCoordinateSystem`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AccelerometerLocalCoordinateSystem {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "device"))]
    Device,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "screen"))]
    Screen,
}
