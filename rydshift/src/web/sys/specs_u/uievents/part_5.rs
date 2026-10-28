// What `uievents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TextEvent {
    /// `TextEvent.data`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TextEvent.data`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> String {
        match self.absent {}
    }

    /// `TextEvent.initTextEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TextEvent.initTextEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initTextEvent"))]
    pub fn init_text_event(&self, type_: &str) {
        let _ = type_;
        match self.absent {}
    }

    /// `TextEvent.initTextEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TextEvent.initTextEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initTextEvent"))]
    pub fn init_text_event_with_bubbles(&self, type_: &str, bubbles: bool) {
        let _ = (type_, bubbles);
        match self.absent {}
    }

    /// `TextEvent.initTextEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TextEvent.initTextEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initTextEvent"))]
    pub fn init_text_event_with_bubbles_and_cancelable(
        &self,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
    ) {
        let _ = (type_, bubbles, cancelable);
        match self.absent {}
    }

    /// `TextEvent.initTextEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TextEvent.initTextEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initTextEvent"))]
    pub fn init_text_event_with_bubbles_and_cancelable_and_view(
        &self,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
        view: Option<&Window>,
    ) {
        let _ = (type_, bubbles, cancelable, view);
        match self.absent {}
    }

    /// `TextEvent.initTextEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TextEvent.initTextEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initTextEvent"))]
    pub fn init_text_event_with_bubbles_and_cancelable_and_view_and_data(
        &self,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
        view: Option<&Window>,
        data: &str,
    ) {
        let _ = (type_, bubbles, cancelable, view, data);
        match self.absent {}
    }
}

/// The dictionary `UIEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct UiEventInit {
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
}

/// The dictionary `FocusEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct FocusEventInit {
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
    #[cfg_attr(rydshift, rydshift_tool::web(member = "relatedTarget"))]
    pub related_target: Option<Option<EventTarget>>,
}

/// The dictionary `InputEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct InputEventInit {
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
    #[cfg_attr(rydshift, rydshift_tool::web(member = "data"))]
    pub data: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isComposing"))]
    pub is_composing: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "inputType"))]
    pub input_type: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dataTransfer"))]
    pub data_transfer: Option<Option<DataTransfer>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "targetRanges"))]
    pub target_ranges: Option<Vec<StaticRange>>,
}
