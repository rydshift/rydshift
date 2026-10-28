// What `orientation-sensor` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `OrientationSensor`: [MDN](https://developer.mozilla.org/docs/Web/API/OrientationSensor).
/// Shipped by Blink, not by every engine (browser-compat-data `api.OrientationSensor`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OrientationSensor"))]
pub struct OrientationSensor {
    pub(in crate::web::sys) parent: Sensor,
}

impl std::ops::Deref for OrientationSensor {
    type Target = Sensor;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Sensor {
        &self.parent
    }
}

impl Clone for OrientationSensor {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OrientationSensor {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OrientationSensor {}

impl Handle for OrientationSensor {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for OrientationSensor {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "OrientationSensor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl OrientationSensor {
    /// `OrientationSensor.quaternion`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.OrientationSensor.quaternion`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "quaternion"))]
    pub fn quaternion(&self) -> Option<Vec<f64>> {
        match self.absent {}
    }

    /// `OrientationSensor.populateMatrix`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.OrientationSensor.populateMatrix`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "populateMatrix", throws))]
    pub fn populate_matrix(
        &self,
        target_matrix: RotationMatrixType,
    ) -> Result<(), OrientationSensorPopulateMatrixError> {
        let _ = target_matrix;
        match self.absent {}
    }
}

/// `AbsoluteOrientationSensor`: [MDN](https://developer.mozilla.org/docs/Web/API/AbsoluteOrientationSensor).
/// Shipped by Blink, not by every engine (browser-compat-data `api.AbsoluteOrientationSensor`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AbsoluteOrientationSensor"))]
pub struct AbsoluteOrientationSensor {
    pub(in crate::web::sys) parent: OrientationSensor,
}

impl std::ops::Deref for AbsoluteOrientationSensor {
    type Target = OrientationSensor;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &OrientationSensor {
        &self.parent
    }
}

impl Clone for AbsoluteOrientationSensor {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AbsoluteOrientationSensor {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AbsoluteOrientationSensor {}

impl Handle for AbsoluteOrientationSensor {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AbsoluteOrientationSensor {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "AbsoluteOrientationSensor")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AbsoluteOrientationSensor {
    /// `new AbsoluteOrientationSensor(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AbsoluteOrientationSensor.AbsoluteOrientationSensor`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "AbsoluteOrientationSensor")
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::AbsoluteOrientationSensor,
    ) -> AbsoluteOrientationSensor {
        let _ = feature;
        match scope.absent {}
    }

    /// `new AbsoluteOrientationSensor(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AbsoluteOrientationSensor.AbsoluteOrientationSensor`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "AbsoluteOrientationSensor")
    )]
    pub fn new_with_sensor_options(
        scope: &Window,
        feature: crate::web::sys::features::AbsoluteOrientationSensor,
        sensor_options: &OrientationSensorOptions,
    ) -> AbsoluteOrientationSensor {
        let _ = (feature, sensor_options);
        match scope.absent {}
    }
}

/// `RelativeOrientationSensor`: [MDN](https://developer.mozilla.org/docs/Web/API/RelativeOrientationSensor).
/// Shipped by Blink, not by every engine (browser-compat-data `api.RelativeOrientationSensor`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RelativeOrientationSensor"))]
pub struct RelativeOrientationSensor {
    pub(in crate::web::sys) parent: OrientationSensor,
}

impl std::ops::Deref for RelativeOrientationSensor {
    type Target = OrientationSensor;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &OrientationSensor {
        &self.parent
    }
}

impl Clone for RelativeOrientationSensor {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RelativeOrientationSensor {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RelativeOrientationSensor {}

impl Handle for RelativeOrientationSensor {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RelativeOrientationSensor {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "RelativeOrientationSensor")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
