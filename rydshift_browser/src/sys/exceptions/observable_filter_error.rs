// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// What `OrientationSensorPopulateMatrix` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum OrientationSensorPopulateMatrixError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotReadableError"))]
    NotReadable(DomException),
}

impl From<OrientationSensorPopulateMatrixError> for crate::Error {
    fn from(error: OrientationSensorPopulateMatrixError) -> Self {
        match error {
            OrientationSensorPopulateMatrixError::Type(error) => crate::Error::Js(error),
            OrientationSensorPopulateMatrixError::NotReadable(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RemotePlaybackCancelWatchAvailability` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RemotePlaybackCancelWatchAvailabilityError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
    Operation(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
}

impl From<RemotePlaybackCancelWatchAvailabilityError> for crate::Error {
    fn from(error: RemotePlaybackCancelWatchAvailabilityError) -> Self {
        match error {
            RemotePlaybackCancelWatchAvailabilityError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::NotFound(error) => crate::Error::Dom(error),
            RemotePlaybackCancelWatchAvailabilityError::Operation(error) => {
                crate::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::InvalidAccess(error) => {
                crate::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::NotSupported(error) => {
                crate::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::NotAllowed(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `RemotePlaybackPrompt` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RemotePlaybackPromptError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
    Operation(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
}

impl From<RemotePlaybackPromptError> for crate::Error {
    fn from(error: RemotePlaybackPromptError) -> Self {
        match error {
            RemotePlaybackPromptError::InvalidState(error) => crate::Error::Dom(error),
            RemotePlaybackPromptError::Operation(error) => crate::Error::Dom(error),
            RemotePlaybackPromptError::InvalidAccess(error) => crate::Error::Dom(error),
            RemotePlaybackPromptError::NotSupported(error) => crate::Error::Dom(error),
            RemotePlaybackPromptError::NotFound(error) => crate::Error::Dom(error),
            RemotePlaybackPromptError::NotAllowed(error) => crate::Error::Dom(error),
        }
    }
}

/// What `StorageAccessHandleSessionStorage` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum StorageAccessHandleSessionStorageError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<StorageAccessHandleSessionStorageError> for crate::Error {
    fn from(error: StorageAccessHandleSessionStorageError) -> Self {
        match error {
            StorageAccessHandleSessionStorageError::InvalidState(error) => crate::Error::Dom(error),
            StorageAccessHandleSessionStorageError::Security(error) => crate::Error::Dom(error),
        }
    }
}
