// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ToggleEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/ToggleEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ToggleEvent"))]
pub struct ToggleEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for ToggleEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for ToggleEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ToggleEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ToggleEvent {}

impl Handle for ToggleEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ToggleEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ToggleEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ToggleEvent {
    /// `new ToggleEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ToggleEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<ToggleEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new ToggleEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ToggleEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &ToggleEventInit,
    ) -> Result<ToggleEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `ToggleEvent.oldState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oldState"))]
    pub fn old_state(&self) -> String {
        match self.absent {}
    }

    /// `ToggleEvent.newState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "newState"))]
    pub fn new_state(&self) -> String {
        match self.absent {}
    }

    /// `ToggleEvent.source`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ToggleEvent.source`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "source"))]
    pub fn source(&self, feature: crate::web::sys::features::ToggleEventSource) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }
}

/// `CommandEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/CommandEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CommandEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CommandEvent"))]
pub struct CommandEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for CommandEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for CommandEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CommandEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CommandEvent {}

impl Handle for CommandEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CommandEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CommandEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CommandEvent {
    /// `new CommandEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CommandEvent.CommandEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CommandEvent", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::CommandEvent,
        type_: &str,
    ) -> Result<CommandEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new CommandEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CommandEvent.CommandEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CommandEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::web::sys::features::CommandEvent,
        type_: &str,
        event_init_dict: &CommandEventInit,
    ) -> Result<CommandEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `CommandEvent.source`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CommandEvent.source`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "source"))]
    pub fn source(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `CommandEvent.command`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CommandEvent.command`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "command"))]
    pub fn command(&self) -> String {
        match self.absent {}
    }
}
