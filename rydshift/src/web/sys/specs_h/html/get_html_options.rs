// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `GetHTMLOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GetHtmlOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "serializableShadowRoots"))]
    pub serializable_shadow_roots: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shadowRoots"))]
    pub shadow_roots: Option<Vec<ShadowRoot>>,
}

/// The dictionary `ShowPopoverOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ShowPopoverOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "source"))]
    pub source: Option<HtmlElement>,
}

/// The dictionary `TogglePopoverOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TogglePopoverOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "source"))]
    pub source: Option<HtmlElement>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "force"))]
    pub force: Option<bool>,
}

/// The enumeration `CanPlayTypeResult`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanPlayTypeResult {
    #[cfg_attr(rydshift, rydshift_tool::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "maybe"))]
    Maybe,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "probably"))]
    Probably,
}

/// The enumeration `TextTrackKind`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextTrackKind {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "subtitles"))]
    Subtitles,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "captions"))]
    Captions,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "descriptions"))]
    Descriptions,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "chapters"))]
    Chapters,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "metadata"))]
    Metadata,
}

/// The enumeration `TextTrackMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextTrackMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "disabled"))]
    Disabled,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "hidden"))]
    Hidden,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "showing"))]
    Showing,
}

/// The dictionary `TrackEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TrackEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "track"))]
    pub track: Option<Option<VideoTrackOrAudioTrackOrTextTrack>>,
}

/// The enumeration `SelectionMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SelectionMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "select"))]
    Select,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "start"))]
    Start,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "end"))]
    End,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "preserve"))]
    Preserve,
}

/// The dictionary `SubmitEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SubmitEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "submitter"))]
    pub submitter: Option<Option<HtmlElement>>,
}

/// The dictionary `FormDataEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct FormDataEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "formData"))]
    pub form_data: FormData,
}

/// The dictionary `AssignedNodesOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AssignedNodesOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "flatten"))]
    pub flatten: Option<bool>,
}

/// The dictionary `CanvasRenderingContext2DSettings`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CanvasRenderingContext2DSettings {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "alpha"))]
    pub alpha: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "desynchronized"))]
    pub desynchronized: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorSpace"))]
    pub color_space: Option<PredefinedColorSpace>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorType"))]
    pub color_type: Option<CanvasColorType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "willReadFrequently"))]
    pub will_read_frequently: Option<bool>,
}

/// The enumeration `ImageSmoothingQuality`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImageSmoothingQuality {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "low"))]
    Low,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "high"))]
    High,
}

/// The enumeration `CanvasFillRule`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasFillRule {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "nonzero"))]
    Nonzero,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "evenodd"))]
    Evenodd,
}

/// The dictionary `ImageDataSettings`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ImageDataSettings {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorSpace"))]
    pub color_space: Option<PredefinedColorSpace>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pixelFormat"))]
    pub pixel_format: Option<ImageDataPixelFormat>,
}

/// The enumeration `CanvasLineCap`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasLineCap {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "butt"))]
    Butt,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "round"))]
    Round,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "square"))]
    Square,
}
