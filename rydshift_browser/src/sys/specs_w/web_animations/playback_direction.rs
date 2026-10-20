// What `web-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `PlaybackDirection`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PlaybackDirection {
    #[cfg_attr(rydshift, rydshift::host(value = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift::host(value = "reverse"))]
    Reverse,
    #[cfg_attr(rydshift, rydshift::host(value = "alternate"))]
    Alternate,
    #[cfg_attr(rydshift, rydshift::host(value = "alternate-reverse"))]
    AlternateReverse,
}
