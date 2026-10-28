// What `webidl` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `QuotaExceededError`: [MDN](https://developer.mozilla.org/docs/Web/API/QuotaExceededError).
/// Shipped by Blink, not by every engine (browser-compat-data `api.QuotaExceededError`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "QuotaExceededError"))]
pub struct QuotaExceededError {
    pub(in crate::web::sys) parent: DomException,
}

impl std::ops::Deref for QuotaExceededError {
    type Target = DomException;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &DomException {
        &self.parent
    }
}

impl Clone for QuotaExceededError {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for QuotaExceededError {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for QuotaExceededError {}

impl Handle for QuotaExceededError {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for QuotaExceededError {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "QuotaExceededError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl QuotaExceededError {
    /// `new QuotaExceededError(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.QuotaExceededError.QuotaExceededError`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "QuotaExceededError", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::QuotaExceededError,
    ) -> Result<QuotaExceededError, RangeError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `new QuotaExceededError(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.QuotaExceededError.QuotaExceededError`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "QuotaExceededError", throws)
    )]
    pub fn new_with_message(
        scope: &Global,
        feature: crate::web::sys::features::QuotaExceededError,
        message: &str,
    ) -> Result<QuotaExceededError, RangeError> {
        let _ = (feature, message);
        match scope.absent {}
    }

    /// `new QuotaExceededError(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.QuotaExceededError.QuotaExceededError`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "QuotaExceededError", throws)
    )]
    pub fn new_with_message_and_options(
        scope: &Global,
        feature: crate::web::sys::features::QuotaExceededError,
        message: &str,
        options: &QuotaExceededErrorOptions,
    ) -> Result<QuotaExceededError, RangeError> {
        let _ = (feature, message, options);
        match scope.absent {}
    }

    /// `QuotaExceededError.quota`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.QuotaExceededError.quota`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "quota"))]
    pub fn quota(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `QuotaExceededError.requested`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.QuotaExceededError.requested`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "requested"))]
    pub fn requested(&self) -> Option<f64> {
        match self.absent {}
    }
}

/// `DOMException`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMException).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMException"))]
pub struct DomException {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DomException {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomException {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomException {}

impl Handle for DomException {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomException {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMException"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DomException {
    /// `new DOMException(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMException"))]
    pub fn new(scope: &Global) -> DomException {
        match scope.absent {}
    }

    /// `new DOMException(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMException"))]
    pub fn new_with_message(scope: &Global, message: &str) -> DomException {
        let _ = message;
        match scope.absent {}
    }

    /// `new DOMException(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMException"))]
    pub fn new_with_message_and_name(scope: &Global, message: &str, name: &str) -> DomException {
        let _ = (message, name);
        match scope.absent {}
    }

    /// `DOMException.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `DOMException.message`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message"))]
    pub fn message(&self) -> String {
        match self.absent {}
    }

    /// `DOMException.code`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DOMException.code`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "code"))]
    pub fn code(&self) -> u16 {
        match self.absent {}
    }
}
