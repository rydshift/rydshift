// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ErrorEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/ErrorEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ErrorEvent"))]
pub struct ErrorEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for ErrorEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for ErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ErrorEvent {}

impl Handle for ErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ErrorEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ErrorEvent {
    /// `new ErrorEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ErrorEvent", throws))]
    pub fn new(scope: &Global, type_: &str) -> Result<ErrorEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new ErrorEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ErrorEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Global,
        type_: &str,
        event_init_dict: &ErrorEventInit,
    ) -> Result<ErrorEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `ErrorEvent.message`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message"))]
    pub fn message(&self) -> String {
        match self.absent {}
    }

    /// `ErrorEvent.filename`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "filename"))]
    pub fn filename(&self) -> String {
        match self.absent {}
    }

    /// `ErrorEvent.lineno`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lineno"))]
    pub fn lineno(&self) -> u32 {
        match self.absent {}
    }

    /// `ErrorEvent.colno`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "colno"))]
    pub fn colno(&self) -> u32 {
        match self.absent {}
    }

    /// `ErrorEvent.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "error"))]
    pub fn error(&self) -> JsValue {
        match self.absent {}
    }
}

/// `PromiseRejectionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PromiseRejectionEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PromiseRejectionEvent"))]
pub struct PromiseRejectionEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for PromiseRejectionEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PromiseRejectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PromiseRejectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PromiseRejectionEvent {}

impl Handle for PromiseRejectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PromiseRejectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PromiseRejectionEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PromiseRejectionEvent {
    /// `new PromiseRejectionEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PromiseRejectionEvent", throws)
    )]
    pub fn new(
        scope: &Global,
        type_: &str,
        event_init_dict: &PromiseRejectionEventInit,
    ) -> Result<PromiseRejectionEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `PromiseRejectionEvent.promise`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "promise"))]
    pub fn promise(&self) -> JsValue {
        match self.absent {}
    }

    /// `PromiseRejectionEvent.reason`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "reason"))]
    pub fn reason(&self) -> JsValue {
        match self.absent {}
    }
}
