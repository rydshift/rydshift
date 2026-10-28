// What `css-font-loading` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `FontFaceDescriptors`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct FontFaceDescriptors {
    #[cfg_attr(rydshift, rydshift::web(member = "style"))]
    pub style: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "weight"))]
    pub weight: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "stretch"))]
    pub stretch: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "unicodeRange"))]
    pub unicode_range: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "featureSettings"))]
    pub feature_settings: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "variationSettings"))]
    pub variation_settings: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "display"))]
    pub display: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "ascentOverride"))]
    pub ascent_override: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "descentOverride"))]
    pub descent_override: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "lineGapOverride"))]
    pub line_gap_override: Option<String>,
}

/// The enumeration `FontFaceLoadStatus`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FontFaceLoadStatus {
    #[cfg_attr(rydshift, rydshift::web(value = "unloaded"))]
    Unloaded,
    #[cfg_attr(rydshift, rydshift::web(value = "loading"))]
    Loading,
    #[cfg_attr(rydshift, rydshift::web(value = "loaded"))]
    Loaded,
    #[cfg_attr(rydshift, rydshift::web(value = "error"))]
    Error,
}

/// The dictionary `FontFaceSetLoadEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct FontFaceSetLoadEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "fontfaces"))]
    pub fontfaces: Option<Vec<FontFace>>,
}

/// The enumeration `FontFaceSetLoadStatus`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FontFaceSetLoadStatus {
    #[cfg_attr(rydshift, rydshift::web(value = "loading"))]
    Loading,
    #[cfg_attr(rydshift, rydshift::web(value = "loaded"))]
    Loaded,
}
