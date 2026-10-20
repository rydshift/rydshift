// What `accelerometer` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GravitySensor {
    /// `new GravitySensor(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GravitySensor.GravitySensor`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "GravitySensor"))]
    pub fn new(scope: &Window, feature: crate::features::GravitySensor) -> GravitySensor {
        let _ = feature;
        match scope.absent {}
    }

    /// `new GravitySensor(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GravitySensor.GravitySensor`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "GravitySensor"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::features::GravitySensor,
        options: &AccelerometerSensorOptions,
    ) -> GravitySensor {
        let _ = (feature, options);
        match scope.absent {}
    }
}

/// The dictionary `AccelerometerSensorOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AccelerometerSensorOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "frequency"))]
    pub frequency: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "referenceFrame"))]
    pub reference_frame: Option<AccelerometerLocalCoordinateSystem>,
}

/// The enumeration `AccelerometerLocalCoordinateSystem`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AccelerometerLocalCoordinateSystem {
    #[cfg_attr(rydshift, rydshift::host(value = "device"))]
    Device,
    #[cfg_attr(rydshift, rydshift::host(value = "screen"))]
    Screen,
}
