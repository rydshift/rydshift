// What `orientation-sensor` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RelativeOrientationSensor {
    /// `new RelativeOrientationSensor(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.RelativeOrientationSensor.RelativeOrientationSensor`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "RelativeOrientationSensor"))]
    pub fn new(
        scope: &Window,
        feature: crate::features::RelativeOrientationSensor,
    ) -> RelativeOrientationSensor {
        let _ = feature;
        match scope.absent {}
    }

    /// `new RelativeOrientationSensor(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.RelativeOrientationSensor.RelativeOrientationSensor`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "RelativeOrientationSensor"))]
    pub fn new_with_sensor_options(
        scope: &Window,
        feature: crate::features::RelativeOrientationSensor,
        sensor_options: &OrientationSensorOptions,
    ) -> RelativeOrientationSensor {
        let _ = (feature, sensor_options);
        match scope.absent {}
    }
}

/// The dictionary `OrientationSensorOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct OrientationSensorOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "frequency"))]
    pub frequency: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "referenceFrame"))]
    pub reference_frame: Option<OrientationSensorLocalCoordinateSystem>,
}

/// The enumeration `OrientationSensorLocalCoordinateSystem`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OrientationSensorLocalCoordinateSystem {
    #[cfg_attr(rydshift, rydshift::host(value = "device"))]
    Device,
    #[cfg_attr(rydshift, rydshift::host(value = "screen"))]
    Screen,
}
