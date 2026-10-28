// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `ObservableFinally` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ObservableFinallyError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ObservableFinallyError> for crate::web::Error {
    fn from(error: ObservableFinallyError) -> Self {
        match error {
            ObservableFinallyError::Type(error) => crate::web::Error::Js(error),
            ObservableFinallyError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `OrientationSensorPopulateMatrix` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum OrientationSensorPopulateMatrixError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotReadableError"))]
    NotReadable(DomException),
}

impl From<OrientationSensorPopulateMatrixError> for crate::web::Error {
    fn from(error: OrientationSensorPopulateMatrixError) -> Self {
        match error {
            OrientationSensorPopulateMatrixError::Type(error) => crate::web::Error::Js(error),
            OrientationSensorPopulateMatrixError::NotReadable(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `RemotePlaybackCancelWatchAvailability` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RemotePlaybackCancelWatchAvailabilityError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "OperationError"))]
    Operation(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
}

impl From<RemotePlaybackCancelWatchAvailabilityError> for crate::web::Error {
    fn from(error: RemotePlaybackCancelWatchAvailabilityError) -> Self {
        match error {
            RemotePlaybackCancelWatchAvailabilityError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::NotFound(error) => {
                crate::web::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::Operation(error) => {
                crate::web::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::InvalidAccess(error) => {
                crate::web::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::NotSupported(error) => {
                crate::web::Error::Dom(error)
            }
            RemotePlaybackCancelWatchAvailabilityError::NotAllowed(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `RemotePlaybackPrompt` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RemotePlaybackPromptError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "OperationError"))]
    Operation(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
}

impl From<RemotePlaybackPromptError> for crate::web::Error {
    fn from(error: RemotePlaybackPromptError) -> Self {
        match error {
            RemotePlaybackPromptError::InvalidState(error) => crate::web::Error::Dom(error),
            RemotePlaybackPromptError::Operation(error) => crate::web::Error::Dom(error),
            RemotePlaybackPromptError::InvalidAccess(error) => crate::web::Error::Dom(error),
            RemotePlaybackPromptError::NotSupported(error) => crate::web::Error::Dom(error),
            RemotePlaybackPromptError::NotFound(error) => crate::web::Error::Dom(error),
            RemotePlaybackPromptError::NotAllowed(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `StorageAccessHandleSessionStorage` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum StorageAccessHandleSessionStorageError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<StorageAccessHandleSessionStorageError> for crate::web::Error {
    fn from(error: StorageAccessHandleSessionStorageError) -> Self {
        match error {
            StorageAccessHandleSessionStorageError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            StorageAccessHandleSessionStorageError::Security(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `StorageAccessHandleLocalStorage` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum StorageAccessHandleLocalStorageError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<StorageAccessHandleLocalStorageError> for crate::web::Error {
    fn from(error: StorageAccessHandleLocalStorageError) -> Self {
        match error {
            StorageAccessHandleLocalStorageError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            StorageAccessHandleLocalStorageError::Security(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `CaptureControllerGetSupportedZoomLevels` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CaptureControllerGetSupportedZoomLevelsError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<CaptureControllerGetSupportedZoomLevelsError> for crate::web::Error {
    fn from(error: CaptureControllerGetSupportedZoomLevelsError) -> Self {
        match error {
            CaptureControllerGetSupportedZoomLevelsError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            CaptureControllerGetSupportedZoomLevelsError::NotSupported(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `ScreenOrientationUnlock` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ScreenOrientationUnlockError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<ScreenOrientationUnlockError> for crate::web::Error {
    fn from(error: ScreenOrientationUnlockError) -> Self {
        match error {
            ScreenOrientationUnlockError::InvalidState(error) => crate::web::Error::Dom(error),
            ScreenOrientationUnlockError::Security(error) => crate::web::Error::Dom(error),
        }
    }
}
