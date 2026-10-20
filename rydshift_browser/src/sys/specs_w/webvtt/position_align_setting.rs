// What `webvtt` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `PositionAlignSetting`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PositionAlignSetting {
    #[cfg_attr(rydshift, rydshift::host(value = "line-left"))]
    LineLeft,
    #[cfg_attr(rydshift, rydshift::host(value = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift::host(value = "line-right"))]
    LineRight,
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
}

/// The enumeration `AlignSetting`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AlignSetting {
    #[cfg_attr(rydshift, rydshift::host(value = "start"))]
    Start,
    #[cfg_attr(rydshift, rydshift::host(value = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift::host(value = "end"))]
    End,
    #[cfg_attr(rydshift, rydshift::host(value = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift::host(value = "right"))]
    Right,
}

/// The enumeration `ScrollSetting`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollSetting {
    #[cfg_attr(rydshift, rydshift::host(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift::host(value = "up"))]
    Up,
}
