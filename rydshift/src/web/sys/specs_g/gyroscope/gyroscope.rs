// What `gyroscope` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Gyroscope`: [MDN](https://developer.mozilla.org/docs/Web/API/Gyroscope).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Gyroscope"))]
pub struct Gyroscope {
    pub(in crate::web::sys) parent: Sensor,
}

impl std::ops::Deref for Gyroscope {
    type Target = Sensor;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Sensor {
        &self.parent
    }
}

impl Clone for Gyroscope {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Gyroscope {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Gyroscope {}

impl Handle for Gyroscope {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Gyroscope {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Gyroscope"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Gyroscope {
    /// `new Gyroscope(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope.Gyroscope`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Gyroscope"))]
    pub fn new(scope: &Window, feature: crate::web::sys::features::Gyroscope) -> Gyroscope {
        let _ = feature;
        match scope.absent {}
    }

    /// `new Gyroscope(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope.Gyroscope`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Gyroscope"))]
    pub fn new_with_sensor_options(
        scope: &Window,
        feature: crate::web::sys::features::Gyroscope,
        sensor_options: &GyroscopeSensorOptions,
    ) -> Gyroscope {
        let _ = (feature, sensor_options);
        match scope.absent {}
    }

    /// `Gyroscope.x`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope.x`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `Gyroscope.y`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope.y`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `Gyroscope.z`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope.z`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "z"))]
    pub fn z(&self) -> Option<f64> {
        match self.absent {}
    }
}

/// The dictionary `GyroscopeSensorOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GyroscopeSensorOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frequency"))]
    pub frequency: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "referenceFrame"))]
    pub reference_frame: Option<GyroscopeLocalCoordinateSystem>,
}

/// The enumeration `GyroscopeLocalCoordinateSystem`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GyroscopeLocalCoordinateSystem {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "device"))]
    Device,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "screen"))]
    Screen,
}
