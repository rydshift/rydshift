// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// A `DOMException` named `InvalidModificationError`.
#[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidModificationError"))]
pub struct InvalidModificationError(pub DomException);

impl From<InvalidModificationError> for crate::Error {
    fn from(error: InvalidModificationError) -> Self {
        crate::Error::Dom(error.0)
    }
}

/// A `DOMException` named `OperationError`.
#[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
pub struct OperationError(pub DomException);

impl From<OperationError> for crate::Error {
    fn from(error: OperationError) -> Self {
        crate::Error::Dom(error.0)
    }
}

/// A `DOMException` named `AbortError`.
#[cfg_attr(rydshift, rydshift::host(dom_exception = "AbortError"))]
pub struct AbortError(pub DomException);

impl From<AbortError> for crate::Error {
    fn from(error: AbortError) -> Self {
        crate::Error::Dom(error.0)
    }
}

/// A `DOMException` named `InvalidCharacterError`.
#[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
pub struct InvalidCharacterError(pub DomException);

impl From<InvalidCharacterError> for crate::Error {
    fn from(error: InvalidCharacterError) -> Self {
        crate::Error::Dom(error.0)
    }
}

/// A `DOMException` named `NamespaceError`.
#[cfg_attr(rydshift, rydshift::host(dom_exception = "NamespaceError"))]
pub struct NamespaceError(pub DomException);

impl From<NamespaceError> for crate::Error {
    fn from(error: NamespaceError) -> Self {
        crate::Error::Dom(error.0)
    }
}

/// A `DOMException` named `WrongDocumentError`.
#[cfg_attr(rydshift, rydshift::host(dom_exception = "WrongDocumentError"))]
pub struct WrongDocumentError(pub DomException);

impl From<WrongDocumentError> for crate::Error {
    fn from(error: WrongDocumentError) -> Self {
        crate::Error::Dom(error.0)
    }
}

/// A `DOMException` named `DataCloneError`.
#[cfg_attr(rydshift, rydshift::host(dom_exception = "DataCloneError"))]
pub struct DataCloneError(pub DomException);

impl From<DataCloneError> for crate::Error {
    fn from(error: DataCloneError) -> Self {
        crate::Error::Dom(error.0)
    }
}

/// A `DOMException` named `EncodingError`.
#[cfg_attr(rydshift, rydshift::host(dom_exception = "EncodingError"))]
pub struct EncodingError(pub DomException);

impl From<EncodingError> for crate::Error {
    fn from(error: EncodingError) -> Self {
        crate::Error::Dom(error.0)
    }
}

/// A `DOMException` named `TypeMismatchError`.
#[cfg_attr(rydshift, rydshift::host(dom_exception = "TypeMismatchError"))]
pub struct TypeMismatchError(pub DomException);

impl From<TypeMismatchError> for crate::Error {
    fn from(error: TypeMismatchError) -> Self {
        crate::Error::Dom(error.0)
    }
}

/// What `IdbFactoryOpen` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbFactoryOpenError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<IdbFactoryOpenError> for crate::Error {
    fn from(error: IdbFactoryOpenError) -> Self {
        match error {
            IdbFactoryOpenError::Type(error) => crate::Error::Js(error),
            IdbFactoryOpenError::Security(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbDatabaseTransaction` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbDatabaseTransactionError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<IdbDatabaseTransactionError> for crate::Error {
    fn from(error: IdbDatabaseTransactionError) -> Self {
        match error {
            IdbDatabaseTransactionError::InvalidState(error) => crate::Error::Dom(error),
            IdbDatabaseTransactionError::NotFound(error) => crate::Error::Dom(error),
            IdbDatabaseTransactionError::InvalidAccess(error) => crate::Error::Dom(error),
            IdbDatabaseTransactionError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `IdbDatabaseCreateObjectStore` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbDatabaseCreateObjectStoreError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "ConstraintError"))]
    Constraint(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<IdbDatabaseCreateObjectStoreError> for crate::Error {
    fn from(error: IdbDatabaseCreateObjectStoreError) -> Self {
        match error {
            IdbDatabaseCreateObjectStoreError::InvalidState(error) => crate::Error::Dom(error),
            IdbDatabaseCreateObjectStoreError::TransactionInactive(error) => {
                crate::Error::Dom(error)
            }
            IdbDatabaseCreateObjectStoreError::Syntax(error) => crate::Error::Dom(error),
            IdbDatabaseCreateObjectStoreError::Constraint(error) => crate::Error::Dom(error),
            IdbDatabaseCreateObjectStoreError::InvalidAccess(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbDatabaseDeleteObjectStore` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbDatabaseDeleteObjectStoreError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<IdbDatabaseDeleteObjectStoreError> for crate::Error {
    fn from(error: IdbDatabaseDeleteObjectStoreError) -> Self {
        match error {
            IdbDatabaseDeleteObjectStoreError::InvalidState(error) => crate::Error::Dom(error),
            IdbDatabaseDeleteObjectStoreError::TransactionInactive(error) => {
                crate::Error::Dom(error)
            }
            IdbDatabaseDeleteObjectStoreError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreSetName` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreSetNameError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "ConstraintError"))]
    Constraint(DomException),
}

impl From<IdbObjectStoreSetNameError> for crate::Error {
    fn from(error: IdbObjectStoreSetNameError) -> Self {
        match error {
            IdbObjectStoreSetNameError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreSetNameError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreSetNameError::Constraint(error) => crate::Error::Dom(error),
        }
    }
}
