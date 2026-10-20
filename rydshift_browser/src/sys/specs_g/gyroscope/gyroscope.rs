// What `gyroscope` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Gyroscope`: [MDN](https://developer.mozilla.org/docs/Web/API/Gyroscope).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope`).
#[cfg_attr(rydshift, rydshift::host(interface = "Gyroscope"))]
pub struct Gyroscope {
    pub(in crate::sys) parent: Sensor,
}

impl std::ops::Deref for Gyroscope {
    type Target = Sensor;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Sensor {
        &self.parent
    }
}

impl Clone for Gyroscope {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Gyroscope {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Gyroscope {}

impl Handle for Gyroscope {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Gyroscope {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Gyroscope"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Gyroscope {
    /// `new Gyroscope(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope.Gyroscope`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "Gyroscope"))]
    pub fn new(scope: &Window, feature: crate::features::Gyroscope) -> Gyroscope {
        let _ = feature;
        match scope.absent {}
    }

    /// `new Gyroscope(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope.Gyroscope`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "Gyroscope"))]
    pub fn new_with_sensor_options(
        scope: &Window,
        feature: crate::features::Gyroscope,
        sensor_options: &GyroscopeSensorOptions,
    ) -> Gyroscope {
        let _ = (feature, sensor_options);
        match scope.absent {}
    }

    /// `Gyroscope.x`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope.x`).
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `Gyroscope.y`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope.y`).
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `Gyroscope.z`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope.z`).
    #[cfg_attr(rydshift, rydshift::host(getter = "z"))]
    pub fn z(&self) -> Option<f64> {
        match self.absent {}
    }
}

/// The dictionary `GyroscopeSensorOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GyroscopeSensorOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "frequency"))]
    pub frequency: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "referenceFrame"))]
    pub reference_frame: Option<GyroscopeLocalCoordinateSystem>,
}

/// The enumeration `GyroscopeLocalCoordinateSystem`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GyroscopeLocalCoordinateSystem {
    #[cfg_attr(rydshift, rydshift::host(value = "device"))]
    Device,
    #[cfg_attr(rydshift, rydshift::host(value = "screen"))]
    Screen,
}
