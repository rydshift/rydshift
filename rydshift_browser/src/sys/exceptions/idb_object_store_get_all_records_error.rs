// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// What `IdbObjectStoreOpenKeyCursor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreOpenKeyCursorError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreOpenKeyCursorError> for crate::Error {
    fn from(error: IdbObjectStoreOpenKeyCursorError) -> Self {
        match error {
            IdbObjectStoreOpenKeyCursorError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreOpenKeyCursorError::TransactionInactive(error) => {
                crate::Error::Dom(error)
            }
            IdbObjectStoreOpenKeyCursorError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreIndex` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreIndexError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<IdbObjectStoreIndexError> for crate::Error {
    fn from(error: IdbObjectStoreIndexError) -> Self {
        match error {
            IdbObjectStoreIndexError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreIndexError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreCreateIndex` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreCreateIndexError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "ConstraintError"))]
    Constraint(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<IdbObjectStoreCreateIndexError> for crate::Error {
    fn from(error: IdbObjectStoreCreateIndexError) -> Self {
        match error {
            IdbObjectStoreCreateIndexError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreCreateIndexError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreCreateIndexError::Constraint(error) => crate::Error::Dom(error),
            IdbObjectStoreCreateIndexError::Syntax(error) => crate::Error::Dom(error),
            IdbObjectStoreCreateIndexError::InvalidAccess(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreDeleteIndex` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbObjectStoreDeleteIndexError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<IdbObjectStoreDeleteIndexError> for crate::Error {
    fn from(error: IdbObjectStoreDeleteIndexError) -> Self {
        match error {
            IdbObjectStoreDeleteIndexError::InvalidState(error) => crate::Error::Dom(error),
            IdbObjectStoreDeleteIndexError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbObjectStoreDeleteIndexError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbIndexSetName` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbIndexSetNameError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "ConstraintError"))]
    Constraint(DomException),
}

impl From<IdbIndexSetNameError> for crate::Error {
    fn from(error: IdbIndexSetNameError) -> Self {
        match error {
            IdbIndexSetNameError::InvalidState(error) => crate::Error::Dom(error),
            IdbIndexSetNameError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbIndexSetNameError::Constraint(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbIndexGet` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbIndexGetError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbIndexGetError> for crate::Error {
    fn from(error: IdbIndexGetError) -> Self {
        match error {
            IdbIndexGetError::InvalidState(error) => crate::Error::Dom(error),
            IdbIndexGetError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbIndexGetError::Data(error) => crate::Error::Dom(error),
        }
    }
}
