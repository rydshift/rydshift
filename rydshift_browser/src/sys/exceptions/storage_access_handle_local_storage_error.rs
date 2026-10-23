// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `StorageAccessHandleLocalStorage` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum StorageAccessHandleLocalStorageError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<StorageAccessHandleLocalStorageError> for crate::Error {
    fn from(error: StorageAccessHandleLocalStorageError) -> Self {
        match error {
            StorageAccessHandleLocalStorageError::InvalidState(error) => crate::Error::Dom(error),
            StorageAccessHandleLocalStorageError::Security(error) => crate::Error::Dom(error),
        }
    }
}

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

/// What `SelectionCollapse` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SelectionCollapseError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<SelectionCollapseError> for crate::Error {
    fn from(error: SelectionCollapseError) -> Self {
        match error {
            SelectionCollapseError::InvalidNodeType(error) => crate::Error::Dom(error),
            SelectionCollapseError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `SelectionExtend` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SelectionExtendError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<SelectionExtendError> for crate::Error {
    fn from(error: SelectionExtendError) -> Self {
        match error {
            SelectionExtendError::InvalidState(error) => crate::Error::Dom(error),
            SelectionExtendError::InvalidNodeType(error) => crate::Error::Dom(error),
            SelectionExtendError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `SelectionSetBaseAndExtent` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SelectionSetBaseAndExtentError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
}

impl From<SelectionSetBaseAndExtentError> for crate::Error {
    fn from(error: SelectionSetBaseAndExtentError) -> Self {
        match error {
            SelectionSetBaseAndExtentError::IndexSize(error) => crate::Error::Dom(error),
            SelectionSetBaseAndExtentError::InvalidNodeType(error) => crate::Error::Dom(error),
        }
    }
}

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

/// What `SpeechRecognitionAvailable` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SpeechRecognitionAvailableError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<SpeechRecognitionAvailableError> for crate::Error {
    fn from(error: SpeechRecognitionAvailableError) -> Self {
        match error {
            SpeechRecognitionAvailableError::InvalidState(error) => crate::Error::Dom(error),
            SpeechRecognitionAvailableError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}
