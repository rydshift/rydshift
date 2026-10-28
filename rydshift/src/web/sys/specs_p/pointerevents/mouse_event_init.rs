// What `pointerevents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `MouseEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct MouseEventInit {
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
}

/// The dictionary `WheelEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct WheelEventInit {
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
    #[cfg_attr(rydshift, rydshift_tool::web(member = "deltaX"))]
    pub delta_x: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "deltaY"))]
    pub delta_y: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "deltaZ"))]
    pub delta_z: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "deltaMode"))]
    pub delta_mode: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "momentum"))]
    pub momentum: Option<bool>,
}
