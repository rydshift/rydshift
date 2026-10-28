// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// A `DOMException` named `WrongDocumentError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "WrongDocumentError"))]
pub struct WrongDocumentError(pub DomException);

impl From<WrongDocumentError> for crate::web::Error {
    fn from(error: WrongDocumentError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `QuotaExceededError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "QuotaExceededError"))]
pub struct QuotaExceededErrorException(pub DomException);

impl From<QuotaExceededErrorException> for crate::web::Error {
    fn from(error: QuotaExceededErrorException) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `EncodingError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "EncodingError"))]
pub struct EncodingError(pub DomException);

impl From<EncodingError> for crate::web::Error {
    fn from(error: EncodingError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `DataCloneError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataCloneError"))]
pub struct DataCloneError(pub DomException);

impl From<DataCloneError> for crate::web::Error {
    fn from(error: DataCloneError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `NotReadableError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotReadableError"))]
pub struct NotReadableError(pub DomException);

impl From<NotReadableError> for crate::web::Error {
    fn from(error: NotReadableError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `AbortError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "AbortError"))]
pub struct AbortError(pub DomException);

impl From<AbortError> for crate::web::Error {
    fn from(error: AbortError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `OperationError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "OperationError"))]
pub struct OperationError(pub DomException);

impl From<OperationError> for crate::web::Error {
    fn from(error: OperationError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `NetworkError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NetworkError"))]
pub struct NetworkError(pub DomException);

impl From<NetworkError> for crate::web::Error {
    fn from(error: NetworkError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `TypeMismatchError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "TypeMismatchError"))]
pub struct TypeMismatchError(pub DomException);

impl From<TypeMismatchError> for crate::web::Error {
    fn from(error: TypeMismatchError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// What `FileReaderSyncReadAsArrayBuffer` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum FileReaderSyncReadAsArrayBufferError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<FileReaderSyncReadAsArrayBufferError> for crate::web::Error {
    fn from(error: FileReaderSyncReadAsArrayBufferError) -> Self {
        match error {
            FileReaderSyncReadAsArrayBufferError::Type(error) => crate::web::Error::Js(error),
            FileReaderSyncReadAsArrayBufferError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `FileReaderSyncReadAsBinaryString` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum FileReaderSyncReadAsBinaryStringError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<FileReaderSyncReadAsBinaryStringError> for crate::web::Error {
    fn from(error: FileReaderSyncReadAsBinaryStringError) -> Self {
        match error {
            FileReaderSyncReadAsBinaryStringError::Type(error) => crate::web::Error::Js(error),
            FileReaderSyncReadAsBinaryStringError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `FileReaderSyncReadAsText` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum FileReaderSyncReadAsTextError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<FileReaderSyncReadAsTextError> for crate::web::Error {
    fn from(error: FileReaderSyncReadAsTextError) -> Self {
        match error {
            FileReaderSyncReadAsTextError::Type(error) => crate::web::Error::Js(error),
            FileReaderSyncReadAsTextError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `FileReaderSyncReadAsDataUrl` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum FileReaderSyncReadAsDataUrlError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<FileReaderSyncReadAsDataUrlError> for crate::web::Error {
    fn from(error: FileReaderSyncReadAsDataUrlError) -> Self {
        match error {
            FileReaderSyncReadAsDataUrlError::Type(error) => crate::web::Error::Js(error),
            FileReaderSyncReadAsDataUrlError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `IdbFactoryOpen` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbFactoryOpenError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<IdbFactoryOpenError> for crate::web::Error {
    fn from(error: IdbFactoryOpenError) -> Self {
        match error {
            IdbFactoryOpenError::Type(error) => crate::web::Error::Js(error),
            IdbFactoryOpenError::Security(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbDatabaseTransaction` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbDatabaseTransactionError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<IdbDatabaseTransactionError> for crate::web::Error {
    fn from(error: IdbDatabaseTransactionError) -> Self {
        match error {
            IdbDatabaseTransactionError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbDatabaseTransactionError::NotFound(error) => crate::web::Error::Dom(error),
            IdbDatabaseTransactionError::InvalidAccess(error) => crate::web::Error::Dom(error),
            IdbDatabaseTransactionError::Type(error) => crate::web::Error::Js(error),
        }
    }
}
