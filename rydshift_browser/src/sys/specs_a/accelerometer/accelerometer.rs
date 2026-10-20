// What `accelerometer` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Accelerometer`: [MDN](https://developer.mozilla.org/docs/Web/API/Accelerometer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Accelerometer`).
#[cfg_attr(rydshift, rydshift::host(interface = "Accelerometer"))]
pub struct Accelerometer {
    pub(in crate::sys) parent: Sensor,
}

impl std::ops::Deref for Accelerometer {
    type Target = Sensor;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Sensor {
        &self.parent
    }
}

impl Clone for Accelerometer {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Accelerometer {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Accelerometer {}

impl Handle for Accelerometer {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Accelerometer {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Accelerometer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Accelerometer {
    /// `new Accelerometer(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Accelerometer.Accelerometer`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "Accelerometer"))]
    pub fn new(scope: &Window, feature: crate::features::Accelerometer) -> Accelerometer {
        let _ = feature;
        match scope.absent {}
    }

    /// `new Accelerometer(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Accelerometer.Accelerometer`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "Accelerometer"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::features::Accelerometer,
        options: &AccelerometerSensorOptions,
    ) -> Accelerometer {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `Accelerometer.x`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Accelerometer.x`).
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `Accelerometer.y`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Accelerometer.y`).
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `Accelerometer.z`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Accelerometer.z`).
    #[cfg_attr(rydshift, rydshift::host(getter = "z"))]
    pub fn z(&self) -> Option<f64> {
        match self.absent {}
    }
}

/// `LinearAccelerationSensor`: [MDN](https://developer.mozilla.org/docs/Web/API/LinearAccelerationSensor).
/// Shipped by Blink, not by every engine (browser-compat-data `api.LinearAccelerationSensor`).
#[cfg_attr(rydshift, rydshift::host(interface = "LinearAccelerationSensor"))]
pub struct LinearAccelerationSensor {
    pub(in crate::sys) parent: Accelerometer,
}

impl std::ops::Deref for LinearAccelerationSensor {
    type Target = Accelerometer;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Accelerometer {
        &self.parent
    }
}

impl Clone for LinearAccelerationSensor {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LinearAccelerationSensor {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LinearAccelerationSensor {}

impl Handle for LinearAccelerationSensor {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LinearAccelerationSensor {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "LinearAccelerationSensor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl LinearAccelerationSensor {
    /// `new LinearAccelerationSensor(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LinearAccelerationSensor.LinearAccelerationSensor`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "LinearAccelerationSensor"))]
    pub fn new(
        scope: &Window,
        feature: crate::features::LinearAccelerationSensor,
    ) -> LinearAccelerationSensor {
        let _ = feature;
        match scope.absent {}
    }

    /// `new LinearAccelerationSensor(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LinearAccelerationSensor.LinearAccelerationSensor`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "LinearAccelerationSensor"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::features::LinearAccelerationSensor,
        options: &AccelerometerSensorOptions,
    ) -> LinearAccelerationSensor {
        let _ = (feature, options);
        match scope.absent {}
    }
}

/// `GravitySensor`: [MDN](https://developer.mozilla.org/docs/Web/API/GravitySensor).
/// Shipped by Blink, not by every engine (browser-compat-data `api.GravitySensor`).
#[cfg_attr(rydshift, rydshift::host(interface = "GravitySensor"))]
pub struct GravitySensor {
    pub(in crate::sys) parent: Accelerometer,
}

impl std::ops::Deref for GravitySensor {
    type Target = Accelerometer;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Accelerometer {
        &self.parent
    }
}

impl Clone for GravitySensor {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GravitySensor {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GravitySensor {}

impl Handle for GravitySensor {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GravitySensor {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GravitySensor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
