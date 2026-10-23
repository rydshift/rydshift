// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `CanvasLineJoin`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasLineJoin {
    #[cfg_attr(rydshift, rydshift::host(value = "round"))]
    Round,
    #[cfg_attr(rydshift, rydshift::host(value = "bevel"))]
    Bevel,
    #[cfg_attr(rydshift, rydshift::host(value = "miter"))]
    Miter,
}

/// The enumeration `CanvasTextAlign`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasTextAlign {
    #[cfg_attr(rydshift, rydshift::host(value = "start"))]
    Start,
    #[cfg_attr(rydshift, rydshift::host(value = "end"))]
    End,
    #[cfg_attr(rydshift, rydshift::host(value = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift::host(value = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift::host(value = "center"))]
    Center,
}

/// The enumeration `CanvasTextBaseline`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasTextBaseline {
    #[cfg_attr(rydshift, rydshift::host(value = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift::host(value = "hanging"))]
    Hanging,
    #[cfg_attr(rydshift, rydshift::host(value = "middle"))]
    Middle,
    #[cfg_attr(rydshift, rydshift::host(value = "alphabetic"))]
    Alphabetic,
    #[cfg_attr(rydshift, rydshift::host(value = "ideographic"))]
    Ideographic,
    #[cfg_attr(rydshift, rydshift::host(value = "bottom"))]
    Bottom,
}

/// The enumeration `CanvasDirection`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasDirection {
    #[cfg_attr(rydshift, rydshift::host(value = "ltr"))]
    Ltr,
    #[cfg_attr(rydshift, rydshift::host(value = "rtl"))]
    Rtl,
    #[cfg_attr(rydshift, rydshift::host(value = "inherit"))]
    Inherit,
}

/// The enumeration `CanvasFontKerning`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasFontKerning {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::host(value = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
}

/// The enumeration `CanvasFontStretch`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasFontStretch {
    #[cfg_attr(rydshift, rydshift::host(value = "ultra-condensed"))]
    UltraCondensed,
    #[cfg_attr(rydshift, rydshift::host(value = "extra-condensed"))]
    ExtraCondensed,
    #[cfg_attr(rydshift, rydshift::host(value = "condensed"))]
    Condensed,
    #[cfg_attr(rydshift, rydshift::host(value = "semi-condensed"))]
    SemiCondensed,
    #[cfg_attr(rydshift, rydshift::host(value = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift::host(value = "semi-expanded"))]
    SemiExpanded,
    #[cfg_attr(rydshift, rydshift::host(value = "expanded"))]
    Expanded,
    #[cfg_attr(rydshift, rydshift::host(value = "extra-expanded"))]
    ExtraExpanded,
    #[cfg_attr(rydshift, rydshift::host(value = "ultra-expanded"))]
    UltraExpanded,
}

/// The enumeration `CanvasFontVariantCaps`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasFontVariantCaps {
    #[cfg_attr(rydshift, rydshift::host(value = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift::host(value = "small-caps"))]
    SmallCaps,
    #[cfg_attr(rydshift, rydshift::host(value = "all-small-caps"))]
    AllSmallCaps,
    #[cfg_attr(rydshift, rydshift::host(value = "petite-caps"))]
    PetiteCaps,
    #[cfg_attr(rydshift, rydshift::host(value = "all-petite-caps"))]
    AllPetiteCaps,
    #[cfg_attr(rydshift, rydshift::host(value = "unicase"))]
    Unicase,
    #[cfg_attr(rydshift, rydshift::host(value = "titling-caps"))]
    TitlingCaps,
}

/// The enumeration `CanvasTextRendering`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasTextRendering {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::host(value = "optimizeSpeed"))]
    OptimizeSpeed,
    #[cfg_attr(rydshift, rydshift::host(value = "optimizeLegibility"))]
    OptimizeLegibility,
    #[cfg_attr(rydshift, rydshift::host(value = "geometricPrecision"))]
    GeometricPrecision,
}

/// The enumeration `OffscreenRenderingContextId`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OffscreenRenderingContextId {
    #[cfg_attr(rydshift, rydshift::host(value = "2d"))]
    Value2D,
    #[cfg_attr(rydshift, rydshift::host(value = "bitmaprenderer"))]
    Bitmaprenderer,
    #[cfg_attr(rydshift, rydshift::host(value = "webgl"))]
    Webgl,
    #[cfg_attr(rydshift, rydshift::host(value = "webgl2"))]
    Webgl2,
    #[cfg_attr(rydshift, rydshift::host(value = "webgpu"))]
    Webgpu,
}

/// The dictionary `ImageEncodeOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ImageEncodeOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "quality"))]
    pub quality: Option<f64>,
}

/// The dictionary `ElementDefinitionOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ElementDefinitionOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "extends"))]
    pub extends: Option<String>,
}

/// The dictionary `ValidityStateFlags`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ValidityStateFlags {
    #[cfg_attr(rydshift, rydshift::host(member = "valueMissing"))]
    pub value_missing: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "typeMismatch"))]
    pub type_mismatch: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "patternMismatch"))]
    pub pattern_mismatch: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "tooLong"))]
    pub too_long: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "tooShort"))]
    pub too_short: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "rangeUnderflow"))]
    pub range_underflow: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "rangeOverflow"))]
    pub range_overflow: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "stepMismatch"))]
    pub step_mismatch: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "badInput"))]
    pub bad_input: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "customError"))]
    pub custom_error: Option<bool>,
}

/// The dictionary `ToggleEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ToggleEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "oldState"))]
    pub old_state: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "newState"))]
    pub new_state: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: Option<Option<Element>>,
}
