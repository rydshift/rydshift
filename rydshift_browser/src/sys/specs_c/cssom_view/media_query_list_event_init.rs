// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `MediaQueryListEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaQueryListEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "media"))]
    pub media: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "matches"))]
    pub matches: Option<bool>,
}

/// The enumeration `ScrollBehavior`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollBehavior {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::host(value = "instant"))]
    Instant,
    #[cfg_attr(rydshift, rydshift::host(value = "smooth"))]
    Smooth,
}

/// The enumeration `ScrollLogicalPosition`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollLogicalPosition {
    #[cfg_attr(rydshift, rydshift::host(value = "start"))]
    Start,
    #[cfg_attr(rydshift, rydshift::host(value = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift::host(value = "end"))]
    End,
    #[cfg_attr(rydshift, rydshift::host(value = "nearest"))]
    Nearest,
}

/// The enumeration `ScrollIntoViewContainer`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollIntoViewContainer {
    #[cfg_attr(rydshift, rydshift::host(value = "all"))]
    All,
    #[cfg_attr(rydshift, rydshift::host(value = "nearest"))]
    Nearest,
}
