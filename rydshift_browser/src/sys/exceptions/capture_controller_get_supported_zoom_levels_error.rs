// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `CaptureControllerGetSupportedZoomLevels` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CaptureControllerGetSupportedZoomLevelsError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<CaptureControllerGetSupportedZoomLevelsError> for crate::Error {
    fn from(error: CaptureControllerGetSupportedZoomLevelsError) -> Self {
        match error {
            CaptureControllerGetSupportedZoomLevelsError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            CaptureControllerGetSupportedZoomLevelsError::NotSupported(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `SourceBufferSetMode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SourceBufferSetModeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferSetModeError> for crate::Error {
    fn from(error: SourceBufferSetModeError) -> Self {
        match error {
            SourceBufferSetModeError::InvalidState(error) => crate::Error::Dom(error),
            SourceBufferSetModeError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `SourceBufferSetTimestampOffset` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SourceBufferSetTimestampOffsetError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferSetTimestampOffsetError> for crate::Error {
    fn from(error: SourceBufferSetTimestampOffsetError) -> Self {
        match error {
            SourceBufferSetTimestampOffsetError::InvalidState(error) => crate::Error::Dom(error),
            SourceBufferSetTimestampOffsetError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `SourceBufferSetAppendWindowStart` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SourceBufferSetAppendWindowStartError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferSetAppendWindowStartError> for crate::Error {
    fn from(error: SourceBufferSetAppendWindowStartError) -> Self {
        match error {
            SourceBufferSetAppendWindowStartError::InvalidState(error) => crate::Error::Dom(error),
            SourceBufferSetAppendWindowStartError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `SourceBufferSetAppendWindowEnd` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SourceBufferSetAppendWindowEndError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferSetAppendWindowEndError> for crate::Error {
    fn from(error: SourceBufferSetAppendWindowEndError) -> Self {
        match error {
            SourceBufferSetAppendWindowEndError::InvalidState(error) => crate::Error::Dom(error),
            SourceBufferSetAppendWindowEndError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `SourceBufferAbort` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SourceBufferAbortError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferAbortError> for crate::Error {
    fn from(error: SourceBufferAbortError) -> Self {
        match error {
            SourceBufferAbortError::InvalidState(error) => crate::Error::Dom(error),
            SourceBufferAbortError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `SourceBufferChangeType` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SourceBufferChangeTypeError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<SourceBufferChangeTypeError> for crate::Error {
    fn from(error: SourceBufferChangeTypeError) -> Self {
        match error {
            SourceBufferChangeTypeError::Type(error) => crate::Error::Js(error),
            SourceBufferChangeTypeError::InvalidState(error) => crate::Error::Dom(error),
            SourceBufferChangeTypeError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `SourceBufferRemove` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SourceBufferRemoveError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferRemoveError> for crate::Error {
    fn from(error: SourceBufferRemoveError) -> Self {
        match error {
            SourceBufferRemoveError::InvalidState(error) => crate::Error::Dom(error),
            SourceBufferRemoveError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `ScreenOrientationUnlock` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ScreenOrientationUnlockError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<ScreenOrientationUnlockError> for crate::Error {
    fn from(error: ScreenOrientationUnlockError) -> Self {
        match error {
            ScreenOrientationUnlockError::InvalidState(error) => crate::Error::Dom(error),
            ScreenOrientationUnlockError::Security(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CssNumericValueDiv` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssNumericValueDivError {
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<CssNumericValueDivError> for crate::Error {
    fn from(error: CssNumericValueDivError) -> Self {
        match error {
            CssNumericValueDivError::Range(error) => crate::Error::Js(error),
            CssNumericValueDivError::Type(error) => crate::Error::Js(error),
        }
    }
}
