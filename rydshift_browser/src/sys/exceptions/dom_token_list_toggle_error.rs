// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `DomTokenListToggle` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DomTokenListToggleError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DomTokenListToggleError> for crate::Error {
    fn from(error: DomTokenListToggleError) -> Self {
        match error {
            DomTokenListToggleError::Syntax(error) => crate::Error::Dom(error),
            DomTokenListToggleError::InvalidCharacter(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DomTokenListReplace` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DomTokenListReplaceError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DomTokenListReplaceError> for crate::Error {
    fn from(error: DomTokenListReplaceError) -> Self {
        match error {
            DomTokenListReplaceError::Syntax(error) => crate::Error::Dom(error),
            DomTokenListReplaceError::InvalidCharacter(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DomMatrixReadOnlyConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DomMatrixReadOnlyConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<DomMatrixReadOnlyConstructorError> for crate::Error {
    fn from(error: DomMatrixReadOnlyConstructorError) -> Self {
        match error {
            DomMatrixReadOnlyConstructorError::Type(error) => crate::Error::Js(error),
            DomMatrixReadOnlyConstructorError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ServiceWorkerPostMessage` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ServiceWorkerPostMessageError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataCloneError"))]
    DataClone(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NetworkError"))]
    Network(DomException),
}

impl From<ServiceWorkerPostMessageError> for crate::Error {
    fn from(error: ServiceWorkerPostMessageError) -> Self {
        match error {
            ServiceWorkerPostMessageError::DataClone(error) => crate::Error::Dom(error),
            ServiceWorkerPostMessageError::Network(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ObservableSubscribe` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ObservableSubscribeError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableSubscribeError> for crate::Error {
    fn from(error: ObservableSubscribeError) -> Self {
        match error {
            ObservableSubscribeError::Type(error) => crate::Error::Js(error),
            ObservableSubscribeError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ObservableMap` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ObservableMapError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableMapError> for crate::Error {
    fn from(error: ObservableMapError) -> Self {
        match error {
            ObservableMapError::Type(error) => crate::Error::Js(error),
            ObservableMapError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ObservableFilter` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ObservableFilterError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableFilterError> for crate::Error {
    fn from(error: ObservableFilterError) -> Self {
        match error {
            ObservableFilterError::Type(error) => crate::Error::Js(error),
            ObservableFilterError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ObservableTake` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ObservableTakeError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableTakeError> for crate::Error {
    fn from(error: ObservableTakeError) -> Self {
        match error {
            ObservableTakeError::Type(error) => crate::Error::Js(error),
            ObservableTakeError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ObservableDrop` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ObservableDropError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableDropError> for crate::Error {
    fn from(error: ObservableDropError) -> Self {
        match error {
            ObservableDropError::Type(error) => crate::Error::Js(error),
            ObservableDropError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ObservableInspect` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ObservableInspectError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableInspectError> for crate::Error {
    fn from(error: ObservableInspectError) -> Self {
        match error {
            ObservableInspectError::Type(error) => crate::Error::Js(error),
            ObservableInspectError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ObservableFinally` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ObservableFinallyError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableFinallyError> for crate::Error {
    fn from(error: ObservableFinallyError) -> Self {
        match error {
            ObservableFinallyError::Type(error) => crate::Error::Js(error),
            ObservableFinallyError::Range(error) => crate::Error::Js(error),
        }
    }
}
