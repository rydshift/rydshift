// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `WebGLPowerPreference`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WebGlPowerPreference {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "low-power"))]
    LowPower,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "high-performance"))]
    HighPerformance,
}
