// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `IdbTransactionObjectStore` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbTransactionObjectStoreError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<IdbTransactionObjectStoreError> for crate::Error {
    fn from(error: IdbTransactionObjectStoreError) -> Self {
        match error {
            IdbTransactionObjectStoreError::InvalidState(error) => crate::Error::Dom(error),
            IdbTransactionObjectStoreError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `FileSystemSyncAccessHandleRead` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FileSystemSyncAccessHandleReadError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<FileSystemSyncAccessHandleReadError> for crate::Error {
    fn from(error: FileSystemSyncAccessHandleReadError) -> Self {
        match error {
            FileSystemSyncAccessHandleReadError::InvalidState(error) => crate::Error::Dom(error),
            FileSystemSyncAccessHandleReadError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `FileSystemSyncAccessHandleWrite` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FileSystemSyncAccessHandleWriteError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "QuotaExceededError"))]
    QuotaExceededErrorException(DomException),
}

impl From<FileSystemSyncAccessHandleWriteError> for crate::Error {
    fn from(error: FileSystemSyncAccessHandleWriteError) -> Self {
        match error {
            FileSystemSyncAccessHandleWriteError::InvalidState(error) => crate::Error::Dom(error),
            FileSystemSyncAccessHandleWriteError::Type(error) => crate::Error::Js(error),
            FileSystemSyncAccessHandleWriteError::QuotaExceededErrorException(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `FileSystemSyncAccessHandleTruncate` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FileSystemSyncAccessHandleTruncateError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "QuotaExceededError"))]
    QuotaExceededErrorException(DomException),
}

impl From<FileSystemSyncAccessHandleTruncateError> for crate::Error {
    fn from(error: FileSystemSyncAccessHandleTruncateError) -> Self {
        match error {
            FileSystemSyncAccessHandleTruncateError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            FileSystemSyncAccessHandleTruncateError::Type(error) => crate::Error::Js(error),
            FileSystemSyncAccessHandleTruncateError::QuotaExceededErrorException(error) => {
                crate::Error::Dom(error)
            }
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

/// What `ReadableStreamGetReader` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableStreamGetReaderError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamGetReaderError> for crate::Error {
    fn from(error: ReadableStreamGetReaderError) -> Self {
        match error {
            ReadableStreamGetReaderError::Type(error) => crate::Error::Js(error),
            ReadableStreamGetReaderError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ReadableStreamPipeThrough` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableStreamPipeThroughError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamPipeThroughError> for crate::Error {
    fn from(error: ReadableStreamPipeThroughError) -> Self {
        match error {
            ReadableStreamPipeThroughError::Type(error) => crate::Error::Js(error),
            ReadableStreamPipeThroughError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ReadableStreamDefaultControllerEnqueue` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableStreamDefaultControllerEnqueueError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamDefaultControllerEnqueueError> for crate::Error {
    fn from(error: ReadableStreamDefaultControllerEnqueueError) -> Self {
        match error {
            ReadableStreamDefaultControllerEnqueueError::Type(error) => crate::Error::Js(error),
            ReadableStreamDefaultControllerEnqueueError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ReadableByteStreamControllerByobRequest` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableByteStreamControllerByobRequestError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableByteStreamControllerByobRequestError> for crate::Error {
    fn from(error: ReadableByteStreamControllerByobRequestError) -> Self {
        match error {
            ReadableByteStreamControllerByobRequestError::Type(error) => crate::Error::Js(error),
            ReadableByteStreamControllerByobRequestError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ReadableStreamByobRequestRespond` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableStreamByobRequestRespondError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamByobRequestRespondError> for crate::Error {
    fn from(error: ReadableStreamByobRequestRespondError) -> Self {
        match error {
            ReadableStreamByobRequestRespondError::Type(error) => crate::Error::Js(error),
            ReadableStreamByobRequestRespondError::Range(error) => crate::Error::Js(error),
        }
    }
}
