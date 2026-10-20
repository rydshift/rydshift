// What `CSP` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SecurityPolicyViolationEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/SecurityPolicyViolationEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SecurityPolicyViolationEvent"))]
pub struct SecurityPolicyViolationEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for SecurityPolicyViolationEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for SecurityPolicyViolationEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SecurityPolicyViolationEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SecurityPolicyViolationEvent {}

impl Handle for SecurityPolicyViolationEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SecurityPolicyViolationEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SecurityPolicyViolationEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SecurityPolicyViolationEvent {
    /// `new SecurityPolicyViolationEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "SecurityPolicyViolationEvent", throws)
    )]
    pub fn new(scope: &Global, type_: &str) -> Result<SecurityPolicyViolationEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new SecurityPolicyViolationEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "SecurityPolicyViolationEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Global,
        type_: &str,
        event_init_dict: &SecurityPolicyViolationEventInit,
    ) -> Result<SecurityPolicyViolationEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `SecurityPolicyViolationEvent.documentURI`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "documentURI"))]
    pub fn document_uri(&self) -> String {
        match self.absent {}
    }

    /// `SecurityPolicyViolationEvent.referrer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "referrer"))]
    pub fn referrer(&self) -> String {
        match self.absent {}
    }

    /// `SecurityPolicyViolationEvent.blockedURI`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "blockedURI"))]
    pub fn blocked_uri(&self) -> String {
        match self.absent {}
    }

    /// `SecurityPolicyViolationEvent.effectiveDirective`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "effectiveDirective"))]
    pub fn effective_directive(&self) -> String {
        match self.absent {}
    }

    /// `SecurityPolicyViolationEvent.violatedDirective`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "violatedDirective"))]
    pub fn violated_directive(&self) -> String {
        match self.absent {}
    }

    /// `SecurityPolicyViolationEvent.originalPolicy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "originalPolicy"))]
    pub fn original_policy(&self) -> String {
        match self.absent {}
    }

    /// `SecurityPolicyViolationEvent.sourceFile`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "sourceFile"))]
    pub fn source_file(&self) -> String {
        match self.absent {}
    }

    /// `SecurityPolicyViolationEvent.sample`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "sample"))]
    pub fn sample(&self) -> String {
        match self.absent {}
    }
}

impl SecurityPolicyViolationEvent {
    /// `SecurityPolicyViolationEvent.disposition`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "disposition"))]
    pub fn disposition(&self) -> SecurityPolicyViolationEventDisposition {
        match self.absent {}
    }

    /// `SecurityPolicyViolationEvent.statusCode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "statusCode"))]
    pub fn status_code(&self) -> u16 {
        match self.absent {}
    }

    /// `SecurityPolicyViolationEvent.lineNumber`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "lineNumber"))]
    pub fn line_number(&self) -> u32 {
        match self.absent {}
    }

    /// `SecurityPolicyViolationEvent.columnNumber`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "columnNumber"))]
    pub fn column_number(&self) -> u32 {
        match self.absent {}
    }
}

/// The dictionary `SecurityPolicyViolationEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct SecurityPolicyViolationEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "documentURI"))]
    pub document_uri: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "referrer"))]
    pub referrer: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "blockedURI"))]
    pub blocked_uri: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "violatedDirective"))]
    pub violated_directive: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "effectiveDirective"))]
    pub effective_directive: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "originalPolicy"))]
    pub original_policy: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "sourceFile"))]
    pub source_file: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "sample"))]
    pub sample: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "disposition"))]
    pub disposition: Option<SecurityPolicyViolationEventDisposition>,
    #[cfg_attr(rydshift, rydshift::host(member = "statusCode"))]
    pub status_code: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "lineNumber"))]
    pub line_number: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "columnNumber"))]
    pub column_number: Option<u32>,
}

/// The enumeration `SecurityPolicyViolationEventDisposition`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SecurityPolicyViolationEventDisposition {
    #[cfg_attr(rydshift, rydshift::host(value = "enforce"))]
    Enforce,
    #[cfg_attr(rydshift, rydshift::host(value = "report"))]
    Report,
}
