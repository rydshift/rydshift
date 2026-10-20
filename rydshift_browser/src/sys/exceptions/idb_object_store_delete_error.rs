// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// What `IdbObjectStoreGetAllRecords` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreGetAllRecordsError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreGetAllRecordsError> for crate::Error {
    fn from(error: IdbObjectStoreGetAllRecordsError) -> Self {
        match error {
            IdbObjectStoreGetAllRecordsError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreGetAllRecordsError::TransactionInactive(error) => {
                crate::Error::Dom(error)
            }
            IdbObjectStoreGetAllRecordsError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreCount` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreCountError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreCountError> for crate::Error {
    fn from(error: IdbObjectStoreCountError) -> Self {
        match error {
            IdbObjectStoreCountError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreCountError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreCountError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreOpenCursor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreOpenCursorError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreOpenCursorError> for crate::Error {
    fn from(error: IdbObjectStoreOpenCursorError) -> Self {
        match error {
            IdbObjectStoreOpenCursorError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreOpenCursorError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreOpenCursorError::Data(error) => crate::Error::Dom(error),
        }
    }
}
