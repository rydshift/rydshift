// What `clipboard-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ClipboardEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/ClipboardEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ClipboardEvent"))]
pub struct ClipboardEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for ClipboardEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for ClipboardEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ClipboardEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ClipboardEvent {}

impl Handle for ClipboardEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ClipboardEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ClipboardEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ClipboardEvent {
    /// `new ClipboardEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ClipboardEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<ClipboardEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new ClipboardEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ClipboardEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &ClipboardEventInit,
    ) -> Result<ClipboardEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `ClipboardEvent.clipboardData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clipboardData"))]
    pub fn clipboard_data(&self) -> Option<DataTransfer> {
        match self.absent {}
    }
}

/// `ClipboardChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/ClipboardChangeEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.ClipboardChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ClipboardChangeEvent"))]
pub struct ClipboardChangeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for ClipboardChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for ClipboardChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ClipboardChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ClipboardChangeEvent {}

impl Handle for ClipboardChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ClipboardChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ClipboardChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ClipboardChangeEvent {
    /// `new ClipboardChangeEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ClipboardChangeEvent.ClipboardChangeEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ClipboardChangeEvent"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::ClipboardChangeEvent,
        type_: &str,
    ) -> ClipboardChangeEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new ClipboardChangeEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ClipboardChangeEvent.ClipboardChangeEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ClipboardChangeEvent"))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::web::sys::features::ClipboardChangeEvent,
        type_: &str,
        event_init_dict: &ClipboardChangeEventInit,
    ) -> ClipboardChangeEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `ClipboardChangeEvent.types`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ClipboardChangeEvent.types`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "types"))]
    pub fn types(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `ClipboardChangeEvent.changeId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ClipboardChangeEvent.changeId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "changeId"))]
    pub fn change_id(&self) -> JsValue {
        match self.absent {}
    }
}

/// `ClipboardItem`: [MDN](https://developer.mozilla.org/docs/Web/API/ClipboardItem).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ClipboardItem"))]
pub struct ClipboardItem {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ClipboardItem {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ClipboardItem {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ClipboardItem {}

impl Handle for ClipboardItem {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ClipboardItem {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ClipboardItem"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
