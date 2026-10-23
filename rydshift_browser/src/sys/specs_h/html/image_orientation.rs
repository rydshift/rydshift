// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `ImageOrientation`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImageOrientation {
    #[cfg_attr(rydshift, rydshift::host(value = "from-image"))]
    FromImage,
    #[cfg_attr(rydshift, rydshift::host(value = "flipY"))]
    FlipY,
}

/// The enumeration `PremultiplyAlpha`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PremultiplyAlpha {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "premultiply"))]
    Premultiply,
    #[cfg_attr(rydshift, rydshift::host(value = "default"))]
    Default,
}

/// The enumeration `ColorSpaceConversion`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorSpaceConversion {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "default"))]
    Default,
}

/// The enumeration `ResizeQuality`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ResizeQuality {
    #[cfg_attr(rydshift, rydshift::host(value = "pixelated"))]
    Pixelated,
    #[cfg_attr(rydshift, rydshift::host(value = "low"))]
    Low,
    #[cfg_attr(rydshift, rydshift::host(value = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift::host(value = "high"))]
    High,
}

/// The enumeration `NavigationHistoryBehavior`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NavigationHistoryBehavior {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::host(value = "push"))]
    Push,
    #[cfg_attr(rydshift, rydshift::host(value = "replace"))]
    Replace,
}

/// The enumeration `NavigationFocusReset`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NavigationFocusReset {
    #[cfg_attr(rydshift, rydshift::host(value = "after-transition"))]
    AfterTransition,
    #[cfg_attr(rydshift, rydshift::host(value = "manual"))]
    Manual,
}

/// The enumeration `NavigationScrollBehavior`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NavigationScrollBehavior {
    #[cfg_attr(rydshift, rydshift::host(value = "after-transition"))]
    AfterTransition,
    #[cfg_attr(rydshift, rydshift::host(value = "manual"))]
    Manual,
}

/// The enumeration `WorkerType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WorkerType {
    #[cfg_attr(rydshift, rydshift::host(value = "classic"))]
    Classic,
    #[cfg_attr(rydshift, rydshift::host(value = "module"))]
    Module,
}
