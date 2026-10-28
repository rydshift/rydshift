// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `ImageOrientation`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImageOrientation {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "from-image"))]
    FromImage,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "flipY"))]
    FlipY,
}

/// The enumeration `PremultiplyAlpha`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PremultiplyAlpha {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "premultiply"))]
    Premultiply,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "default"))]
    Default,
}

/// The enumeration `ColorSpaceConversion`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorSpaceConversion {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "default"))]
    Default,
}

/// The enumeration `ResizeQuality`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ResizeQuality {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "pixelated"))]
    Pixelated,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "low"))]
    Low,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "high"))]
    High,
}

/// The enumeration `NavigationHistoryBehavior`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NavigationHistoryBehavior {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "push"))]
    Push,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "replace"))]
    Replace,
}

/// The enumeration `NavigationFocusReset`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NavigationFocusReset {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "after-transition"))]
    AfterTransition,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "manual"))]
    Manual,
}

/// The enumeration `NavigationScrollBehavior`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NavigationScrollBehavior {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "after-transition"))]
    AfterTransition,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "manual"))]
    Manual,
}

/// The enumeration `WorkerType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WorkerType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "classic"))]
    Classic,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "module"))]
    Module,
}
