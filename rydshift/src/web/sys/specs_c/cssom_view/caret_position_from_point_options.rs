// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `CaretPositionFromPointOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CaretPositionFromPointOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shadowRoots"))]
    pub shadow_roots: Option<Vec<ShadowRoot>>,
}

/// The dictionary `CheckVisibilityOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CheckVisibilityOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "checkOpacity"))]
    pub check_opacity: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "checkVisibilityCSS"))]
    pub check_visibility_css: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "contentVisibilityAuto"))]
    pub content_visibility_auto: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "opacityProperty"))]
    pub opacity_property: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "visibilityProperty"))]
    pub visibility_property: Option<bool>,
}

/// The dictionary `ScrollIntoViewOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ScrollIntoViewOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "behavior"))]
    pub behavior: Option<ScrollBehavior>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "block"))]
    pub block: Option<ScrollLogicalPosition>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "inline"))]
    pub inline: Option<ScrollLogicalPosition>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "container"))]
    pub container: Option<ScrollIntoViewContainer>,
}

/// The dictionary `ScrollToOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ScrollToOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "behavior"))]
    pub behavior: Option<ScrollBehavior>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "left"))]
    pub left: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "top"))]
    pub top: Option<f64>,
}

/// The enumeration `ScrollBehavior`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollBehavior {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "instant"))]
    Instant,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "smooth"))]
    Smooth,
}

/// The enumeration `ScrollLogicalPosition`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollLogicalPosition {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "start"))]
    Start,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "end"))]
    End,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "nearest"))]
    Nearest,
}

/// The enumeration `ScrollIntoViewContainer`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollIntoViewContainer {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "all"))]
    All,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "nearest"))]
    Nearest,
}
