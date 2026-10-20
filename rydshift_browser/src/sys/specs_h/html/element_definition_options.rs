// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// The dictionary `CommandEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CommandEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: Option<Option<Element>>,
    #[cfg_attr(rydshift, rydshift::host(member = "command"))]
    pub command: Option<String>,
}

/// The dictionary `CloseWatcherOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CloseWatcherOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `DragEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct DragEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "view"))]
    pub view: Option<Option<Window>>,
    #[cfg_attr(rydshift, rydshift::host(member = "detail"))]
    pub detail: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "which"))]
    pub which: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "sourceCapabilities"))]
    pub source_capabilities: Option<Option<InputDeviceCapabilities>>,
    #[cfg_attr(rydshift, rydshift::host(member = "ctrlKey"))]
    pub ctrl_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "shiftKey"))]
    pub shift_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "altKey"))]
    pub alt_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "metaKey"))]
    pub meta_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierAltGraph"))]
    pub modifier_alt_graph: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierCapsLock"))]
    pub modifier_caps_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierFn"))]
    pub modifier_fn: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierFnLock"))]
    pub modifier_fn_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierHyper"))]
    pub modifier_hyper: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierNumLock"))]
    pub modifier_num_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierScrollLock"))]
    pub modifier_scroll_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierSuper"))]
    pub modifier_super: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierSymbol"))]
    pub modifier_symbol: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierSymbolLock"))]
    pub modifier_symbol_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "screenX"))]
    pub screen_x: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "screenY"))]
    pub screen_y: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "clientX"))]
    pub client_x: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "clientY"))]
    pub client_y: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "button"))]
    pub button: Option<i16>,
    #[cfg_attr(rydshift, rydshift::host(member = "buttons"))]
    pub buttons: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "relatedTarget"))]
    pub related_target: Option<Option<EventTarget>>,
    #[cfg_attr(rydshift, rydshift::host(member = "movementX"))]
    pub movement_x: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "movementY"))]
    pub movement_y: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "dataTransfer"))]
    pub data_transfer: Option<Option<DataTransfer>>,
}

/// The dictionary `WindowPostMessageOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct WindowPostMessageOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift::host(member = "targetOrigin"))]
    pub target_origin: Option<String>,
}

/// The dictionary `ImageBitmapOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ImageBitmapOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "imageOrientation"))]
    pub image_orientation: Option<ImageOrientation>,
    #[cfg_attr(rydshift, rydshift::host(member = "premultiplyAlpha"))]
    pub premultiply_alpha: Option<PremultiplyAlpha>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorSpaceConversion"))]
    pub color_space_conversion: Option<ColorSpaceConversion>,
    #[cfg_attr(rydshift, rydshift::host(member = "resizeWidth"))]
    pub resize_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "resizeHeight"))]
    pub resize_height: Option<u32>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "resizeQuality"))]
    pub resize_quality: Option<ResizeQuality>,
}

/// The enumeration `ScrollRestoration`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollRestoration {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::host(value = "manual"))]
    Manual,
}

/// The dictionary `NavigationUpdateCurrentEntryOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct NavigationUpdateCurrentEntryOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "state"))]
    pub state: JsValue,
}

/// The dictionary `NavigationResult`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct NavigationResult {}
