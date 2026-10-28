// What `compute-pressure` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `PressureState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PressureState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "nominal"))]
    Nominal,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "fair"))]
    Fair,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "serious"))]
    Serious,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "critical"))]
    Critical,
}
