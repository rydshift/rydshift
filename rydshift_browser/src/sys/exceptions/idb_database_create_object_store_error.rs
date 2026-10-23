// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// What `IdbObjectStoreDelete` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreDeleteError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "ReadOnlyError"))]
    ReadOnly(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreDeleteError> for crate::Error {
    fn from(error: IdbObjectStoreDeleteError) -> Self {
        match error {
            IdbObjectStoreDeleteError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreDeleteError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreDeleteError::ReadOnly(error) => crate::Error::Dom(error),
            IdbObjectStoreDeleteError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreClear` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreClearError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "ReadOnlyError"))]
    ReadOnly(DomException),
}

impl From<IdbObjectStoreClearError> for crate::Error {
    fn from(error: IdbObjectStoreClearError) -> Self {
        match error {
            IdbObjectStoreClearError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreClearError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreClearError::ReadOnly(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreGet` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreGetError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreGetError> for crate::Error {
    fn from(error: IdbObjectStoreGetError) -> Self {
        match error {
            IdbObjectStoreGetError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreGetError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreGetError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreGetKey` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreGetKeyError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreGetKeyError> for crate::Error {
    fn from(error: IdbObjectStoreGetKeyError) -> Self {
        match error {
            IdbObjectStoreGetKeyError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreGetKeyError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreGetKeyError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreGetAll` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreGetAllError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreGetAllError> for crate::Error {
    fn from(error: IdbObjectStoreGetAllError) -> Self {
        match error {
            IdbObjectStoreGetAllError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreGetAllError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreGetAllError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreGetAllKeys` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreGetAllKeysError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreGetAllKeysError> for crate::Error {
    fn from(error: IdbObjectStoreGetAllKeysError) -> Self {
        match error {
            IdbObjectStoreGetAllKeysError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreGetAllKeysError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreGetAllKeysError::Data(error) => crate::Error::Dom(error),
        }
    }
}
