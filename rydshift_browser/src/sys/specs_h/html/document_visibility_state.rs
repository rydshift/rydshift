// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `DocumentVisibilityState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DocumentVisibilityState {
    #[cfg_attr(rydshift, rydshift::host(value = "visible"))]
    Visible,
    #[cfg_attr(rydshift, rydshift::host(value = "hidden"))]
    Hidden,
}

/// The dictionary `SetHTMLUnsafeOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct SetHtmlUnsafeOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "sanitizer"))]
    pub sanitizer: Option<SanitizerOrSanitizerConfigOrSanitizerPresets>,
    #[cfg_attr(rydshift, rydshift::host(member = "runScripts"))]
    pub run_scripts: Option<bool>,
}

/// The dictionary `GetHTMLOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GetHtmlOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "serializableShadowRoots"))]
    pub serializable_shadow_roots: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "shadowRoots"))]
    pub shadow_roots: Option<Vec<ShadowRoot>>,
}

/// The dictionary `StructuredSerializeOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct StructuredSerializeOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
}

/// The dictionary `SharedWorkerOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct SharedWorkerOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "name"))]
    pub name: Option<String>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<WorkerType>,
    #[cfg_attr(rydshift, rydshift::host(member = "credentials"))]
    pub credentials: Option<RequestCredentials>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "extendedLifetime"))]
    pub extended_lifetime: Option<bool>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "sameSiteCookies"))]
    pub same_site_cookies: Option<SameSiteCookiesType>,
}

/// The dictionary `ShowPopoverOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ShowPopoverOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: Option<HtmlElement>,
}

/// The dictionary `TogglePopoverOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct TogglePopoverOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: Option<HtmlElement>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "force"))]
    pub force: Option<bool>,
}

/// The enumeration `CanPlayTypeResult`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanPlayTypeResult {
    #[cfg_attr(rydshift, rydshift::host(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift::host(value = "maybe"))]
    Maybe,
    #[cfg_attr(rydshift, rydshift::host(value = "probably"))]
    Probably,
}

/// The enumeration `TextTrackKind`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextTrackKind {
    #[cfg_attr(rydshift, rydshift::host(value = "subtitles"))]
    Subtitles,
    #[cfg_attr(rydshift, rydshift::host(value = "captions"))]
    Captions,
    #[cfg_attr(rydshift, rydshift::host(value = "descriptions"))]
    Descriptions,
    #[cfg_attr(rydshift, rydshift::host(value = "chapters"))]
    Chapters,
    #[cfg_attr(rydshift, rydshift::host(value = "metadata"))]
    Metadata,
}

/// The enumeration `TextTrackMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextTrackMode {
    #[cfg_attr(rydshift, rydshift::host(value = "disabled"))]
    Disabled,
    #[cfg_attr(rydshift, rydshift::host(value = "hidden"))]
    Hidden,
    #[cfg_attr(rydshift, rydshift::host(value = "showing"))]
    Showing,
}

/// The dictionary `TrackEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct TrackEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "track"))]
    pub track: Option<Option<VideoTrackOrAudioTrackOrTextTrack>>,
}

/// The enumeration `SelectionMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SelectionMode {
    #[cfg_attr(rydshift, rydshift::host(value = "select"))]
    Select,
    #[cfg_attr(rydshift, rydshift::host(value = "start"))]
    Start,
    #[cfg_attr(rydshift, rydshift::host(value = "end"))]
    End,
    #[cfg_attr(rydshift, rydshift::host(value = "preserve"))]
    Preserve,
}

/// The dictionary `SubmitEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct SubmitEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "submitter"))]
    pub submitter: Option<Option<HtmlElement>>,
}

/// The dictionary `FormDataEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct FormDataEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "formData"))]
    pub form_data: FormData,
}

/// The dictionary `AssignedNodesOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AssignedNodesOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "flatten"))]
    pub flatten: Option<bool>,
}

/// The dictionary `CanvasRenderingContext2DSettings`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CanvasRenderingContext2DSettings {
    #[cfg_attr(rydshift, rydshift::host(member = "alpha"))]
    pub alpha: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "desynchronized"))]
    pub desynchronized: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorSpace"))]
    pub color_space: Option<PredefinedColorSpace>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorType"))]
    pub color_type: Option<CanvasColorType>,
    #[cfg_attr(rydshift, rydshift::host(member = "willReadFrequently"))]
    pub will_read_frequently: Option<bool>,
}
