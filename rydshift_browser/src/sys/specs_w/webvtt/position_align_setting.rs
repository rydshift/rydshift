// What `webvtt` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `PositionAlignSetting`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PositionAlignSetting {
    #[cfg_attr(rydshift, rydshift::web(value = "line-left"))]
    LineLeft,
    #[cfg_attr(rydshift, rydshift::web(value = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift::web(value = "line-right"))]
    LineRight,
    #[cfg_attr(rydshift, rydshift::web(value = "auto"))]
    Auto,
}

/// The enumeration `AlignSetting`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AlignSetting {
    #[cfg_attr(rydshift, rydshift::web(value = "start"))]
    Start,
    #[cfg_attr(rydshift, rydshift::web(value = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift::web(value = "end"))]
    End,
    #[cfg_attr(rydshift, rydshift::web(value = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift::web(value = "right"))]
    Right,
}

/// The enumeration `ScrollSetting`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollSetting {
    #[cfg_attr(rydshift, rydshift::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift::web(value = "up"))]
    Up,
}
