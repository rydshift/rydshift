// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `SerialPortReadable` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SerialPortReadableError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<SerialPortReadableError> for crate::Error {
    fn from(error: SerialPortReadableError) -> Self {
        match error {
            SerialPortReadableError::Type(error) => crate::Error::Js(error),
            SerialPortReadableError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `SerialPortSetSignals` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SerialPortSetSignalsError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NetworkError"))]
    Network(DomException),
}

impl From<SerialPortSetSignalsError> for crate::Error {
    fn from(error: SerialPortSetSignalsError) -> Self {
        match error {
            SerialPortSetSignalsError::InvalidState(error) => crate::Error::Dom(error),
            SerialPortSetSignalsError::Type(error) => crate::Error::Js(error),
            SerialPortSetSignalsError::Network(error) => crate::Error::Dom(error),
        }
    }
}

/// What `WebSocketClose` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum WebSocketCloseError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<WebSocketCloseError> for crate::Error {
    fn from(error: WebSocketCloseError) -> Self {
        match error {
            WebSocketCloseError::InvalidAccess(error) => crate::Error::Dom(error),
            WebSocketCloseError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CssStyleSheetInsertRule` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssStyleSheetInsertRuleError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetInsertRuleError> for crate::Error {
    fn from(error: CssStyleSheetInsertRuleError) -> Self {
        match error {
            CssStyleSheetInsertRuleError::Security(error) => crate::Error::Dom(error),
            CssStyleSheetInsertRuleError::NotAllowed(error) => crate::Error::Dom(error),
            CssStyleSheetInsertRuleError::Syntax(error) => crate::Error::Dom(error),
            CssStyleSheetInsertRuleError::IndexSize(error) => crate::Error::Dom(error),
            CssStyleSheetInsertRuleError::HierarchyRequest(error) => crate::Error::Dom(error),
            CssStyleSheetInsertRuleError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CssStyleSheetDeleteRule` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssStyleSheetDeleteRuleError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetDeleteRuleError> for crate::Error {
    fn from(error: CssStyleSheetDeleteRuleError) -> Self {
        match error {
            CssStyleSheetDeleteRuleError::Security(error) => crate::Error::Dom(error),
            CssStyleSheetDeleteRuleError::NotAllowed(error) => crate::Error::Dom(error),
            CssStyleSheetDeleteRuleError::IndexSize(error) => crate::Error::Dom(error),
            CssStyleSheetDeleteRuleError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CssStyleSheetReplace` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssStyleSheetReplaceError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetReplaceError> for crate::Error {
    fn from(error: CssStyleSheetReplaceError) -> Self {
        match error {
            CssStyleSheetReplaceError::NotAllowed(error) => crate::Error::Dom(error),
            CssStyleSheetReplaceError::IndexSize(error) => crate::Error::Dom(error),
            CssStyleSheetReplaceError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CssStyleSheetAddRule` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssStyleSheetAddRuleError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetAddRuleError> for crate::Error {
    fn from(error: CssStyleSheetAddRuleError) -> Self {
        match error {
            CssStyleSheetAddRuleError::Security(error) => crate::Error::Dom(error),
            CssStyleSheetAddRuleError::NotAllowed(error) => crate::Error::Dom(error),
            CssStyleSheetAddRuleError::Syntax(error) => crate::Error::Dom(error),
            CssStyleSheetAddRuleError::IndexSize(error) => crate::Error::Dom(error),
            CssStyleSheetAddRuleError::HierarchyRequest(error) => crate::Error::Dom(error),
            CssStyleSheetAddRuleError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CrashReportContextSet` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CrashReportContextSetError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
}

impl From<CrashReportContextSetError> for crate::Error {
    fn from(error: CrashReportContextSetError) -> Self {
        match error {
            CrashReportContextSetError::InvalidState(error) => crate::Error::Dom(error),
            CrashReportContextSetError::Type(error) => crate::Error::Js(error),
            CrashReportContextSetError::Range(error) => crate::Error::Js(error),
            CrashReportContextSetError::NotAllowed(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CrashReportContextDelete` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CrashReportContextDeleteError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<CrashReportContextDeleteError> for crate::Error {
    fn from(error: CrashReportContextDeleteError) -> Self {
        match error {
            CrashReportContextDeleteError::InvalidState(error) => crate::Error::Dom(error),
            CrashReportContextDeleteError::Type(error) => crate::Error::Js(error),
            CrashReportContextDeleteError::Range(error) => crate::Error::Js(error),
        }
    }
}
