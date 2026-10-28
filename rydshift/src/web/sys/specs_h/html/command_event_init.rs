// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `CommandEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CommandEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "source"))]
    pub source: Option<Option<Element>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "command"))]
    pub command: Option<String>,
}

/// The dictionary `CloseWatcherOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CloseWatcherOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `DragEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct DragEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "view"))]
    pub view: Option<Option<Window>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "detail"))]
    pub detail: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sourceCapabilities"))]
    pub source_capabilities: Option<Option<InputDeviceCapabilities>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "which"))]
    pub which: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ctrlKey"))]
    pub ctrl_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shiftKey"))]
    pub shift_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "altKey"))]
    pub alt_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "metaKey"))]
    pub meta_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierAltGraph"))]
    pub modifier_alt_graph: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierCapsLock"))]
    pub modifier_caps_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierFn"))]
    pub modifier_fn: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierFnLock"))]
    pub modifier_fn_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierHyper"))]
    pub modifier_hyper: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierNumLock"))]
    pub modifier_num_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierScrollLock"))]
    pub modifier_scroll_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierSuper"))]
    pub modifier_super: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierSymbol"))]
    pub modifier_symbol: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifierSymbolLock"))]
    pub modifier_symbol_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "screenX"))]
    pub screen_x: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "screenY"))]
    pub screen_y: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clientX"))]
    pub client_x: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clientY"))]
    pub client_y: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "button"))]
    pub button: Option<i16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "buttons"))]
    pub buttons: Option<u16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "relatedTarget"))]
    pub related_target: Option<Option<EventTarget>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "movementX"))]
    pub movement_x: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "movementY"))]
    pub movement_y: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dataTransfer"))]
    pub data_transfer: Option<Option<DataTransfer>>,
}

/// The dictionary `WindowPostMessageOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct WindowPostMessageOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "targetOrigin"))]
    pub target_origin: Option<String>,
}

/// The dictionary `ImageBitmapOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ImageBitmapOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "imageOrientation"))]
    pub image_orientation: Option<ImageOrientation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "premultiplyAlpha"))]
    pub premultiply_alpha: Option<PremultiplyAlpha>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorSpaceConversion"))]
    pub color_space_conversion: Option<ColorSpaceConversion>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "resizeWidth"))]
    pub resize_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "resizeHeight"))]
    pub resize_height: Option<u32>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "resizeQuality"))]
    pub resize_quality: Option<ResizeQuality>,
}

/// The dictionary `StructuredSerializeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct StructuredSerializeOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
}

/// The enumeration `ScrollRestoration`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollRestoration {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "manual"))]
    Manual,
}

/// The dictionary `NavigationUpdateCurrentEntryOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct NavigationUpdateCurrentEntryOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "state"))]
    pub state: JsValue,
}

/// The dictionary `NavigationResult`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NavigationResult {}

/// The dictionary `NavigationNavigateOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NavigationNavigateOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "info"))]
    pub info: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "state"))]
    pub state: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "history"))]
    pub history: Option<NavigationHistoryBehavior>,
}

/// The dictionary `NavigationReloadOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NavigationReloadOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "info"))]
    pub info: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "state"))]
    pub state: Option<JsValue>,
}

/// The dictionary `NavigationOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NavigationOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "info"))]
    pub info: Option<JsValue>,
}

/// The enumeration `NavigationType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NavigationType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "push"))]
    Push,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "replace"))]
    Replace,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "reload"))]
    Reload,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "traverse"))]
    Traverse,
}
