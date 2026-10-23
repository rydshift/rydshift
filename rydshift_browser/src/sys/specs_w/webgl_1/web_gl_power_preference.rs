// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `WebGLPowerPreference`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WebGlPowerPreference {
    #[cfg_attr(rydshift, rydshift::host(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift::host(value = "low-power"))]
    LowPower,
    #[cfg_attr(rydshift, rydshift::host(value = "high-performance"))]
    HighPerformance,
}
