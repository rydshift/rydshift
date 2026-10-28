// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `SourceBufferSetAppendWindowEnd` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SourceBufferSetAppendWindowEndError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferSetAppendWindowEndError> for crate::web::Error {
    fn from(error: SourceBufferSetAppendWindowEndError) -> Self {
        match error {
            SourceBufferSetAppendWindowEndError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            SourceBufferSetAppendWindowEndError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `SourceBufferAbort` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SourceBufferAbortError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferAbortError> for crate::web::Error {
    fn from(error: SourceBufferAbortError) -> Self {
        match error {
            SourceBufferAbortError::InvalidState(error) => crate::web::Error::Dom(error),
            SourceBufferAbortError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `SourceBufferChangeType` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SourceBufferChangeTypeError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<SourceBufferChangeTypeError> for crate::web::Error {
    fn from(error: SourceBufferChangeTypeError) -> Self {
        match error {
            SourceBufferChangeTypeError::Type(error) => crate::web::Error::Js(error),
            SourceBufferChangeTypeError::InvalidState(error) => crate::web::Error::Dom(error),
            SourceBufferChangeTypeError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `SourceBufferRemove` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SourceBufferRemoveError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferRemoveError> for crate::web::Error {
    fn from(error: SourceBufferRemoveError) -> Self {
        match error {
            SourceBufferRemoveError::InvalidState(error) => crate::web::Error::Dom(error),
            SourceBufferRemoveError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `MediaRecorderStart` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum MediaRecorderStartError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<MediaRecorderStartError> for crate::web::Error {
    fn from(error: MediaRecorderStartError) -> Self {
        match error {
            MediaRecorderStartError::InvalidState(error) => crate::web::Error::Dom(error),
            MediaRecorderStartError::Security(error) => crate::web::Error::Dom(error),
            MediaRecorderStartError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ObservableSubscribe` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ObservableSubscribeError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableSubscribeError> for crate::web::Error {
    fn from(error: ObservableSubscribeError) -> Self {
        match error {
            ObservableSubscribeError::Type(error) => crate::web::Error::Js(error),
            ObservableSubscribeError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ObservableMap` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ObservableMapError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableMapError> for crate::web::Error {
    fn from(error: ObservableMapError) -> Self {
        match error {
            ObservableMapError::Type(error) => crate::web::Error::Js(error),
            ObservableMapError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ObservableFilter` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ObservableFilterError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableFilterError> for crate::web::Error {
    fn from(error: ObservableFilterError) -> Self {
        match error {
            ObservableFilterError::Type(error) => crate::web::Error::Js(error),
            ObservableFilterError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ObservableTake` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ObservableTakeError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableTakeError> for crate::web::Error {
    fn from(error: ObservableTakeError) -> Self {
        match error {
            ObservableTakeError::Type(error) => crate::web::Error::Js(error),
            ObservableTakeError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ObservableDrop` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ObservableDropError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableDropError> for crate::web::Error {
    fn from(error: ObservableDropError) -> Self {
        match error {
            ObservableDropError::Type(error) => crate::web::Error::Js(error),
            ObservableDropError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ObservableInspect` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ObservableInspectError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableInspectError> for crate::web::Error {
    fn from(error: ObservableInspectError) -> Self {
        match error {
            ObservableInspectError::Type(error) => crate::web::Error::Js(error),
            ObservableInspectError::Range(error) => crate::web::Error::Js(error),
        }
    }
}
