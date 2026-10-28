// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `IdbObjectStoreGetAllKeys` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbObjectStoreGetAllKeysError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreGetAllKeysError> for crate::web::Error {
    fn from(error: IdbObjectStoreGetAllKeysError) -> Self {
        match error {
            IdbObjectStoreGetAllKeysError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbObjectStoreGetAllKeysError::TransactionInactive(error) => {
                crate::web::Error::Dom(error)
            }
            IdbObjectStoreGetAllKeysError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreGetAllRecords` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbObjectStoreGetAllRecordsError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreGetAllRecordsError> for crate::web::Error {
    fn from(error: IdbObjectStoreGetAllRecordsError) -> Self {
        match error {
            IdbObjectStoreGetAllRecordsError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbObjectStoreGetAllRecordsError::TransactionInactive(error) => {
                crate::web::Error::Dom(error)
            }
            IdbObjectStoreGetAllRecordsError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreCount` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbObjectStoreCountError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreCountError> for crate::web::Error {
    fn from(error: IdbObjectStoreCountError) -> Self {
        match error {
            IdbObjectStoreCountError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbObjectStoreCountError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbObjectStoreCountError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreOpenCursor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbObjectStoreOpenCursorError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreOpenCursorError> for crate::web::Error {
    fn from(error: IdbObjectStoreOpenCursorError) -> Self {
        match error {
            IdbObjectStoreOpenCursorError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbObjectStoreOpenCursorError::TransactionInactive(error) => {
                crate::web::Error::Dom(error)
            }
            IdbObjectStoreOpenCursorError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreOpenKeyCursor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbObjectStoreOpenKeyCursorError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbObjectStoreOpenKeyCursorError> for crate::web::Error {
    fn from(error: IdbObjectStoreOpenKeyCursorError) -> Self {
        match error {
            IdbObjectStoreOpenKeyCursorError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbObjectStoreOpenKeyCursorError::TransactionInactive(error) => {
                crate::web::Error::Dom(error)
            }
            IdbObjectStoreOpenKeyCursorError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreIndex` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbObjectStoreIndexError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<IdbObjectStoreIndexError> for crate::web::Error {
    fn from(error: IdbObjectStoreIndexError) -> Self {
        match error {
            IdbObjectStoreIndexError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbObjectStoreIndexError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreCreateIndex` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbObjectStoreCreateIndexError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "ConstraintError"))]
    Constraint(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<IdbObjectStoreCreateIndexError> for crate::web::Error {
    fn from(error: IdbObjectStoreCreateIndexError) -> Self {
        match error {
            IdbObjectStoreCreateIndexError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbObjectStoreCreateIndexError::TransactionInactive(error) => {
                crate::web::Error::Dom(error)
            }
            IdbObjectStoreCreateIndexError::Constraint(error) => crate::web::Error::Dom(error),
            IdbObjectStoreCreateIndexError::Syntax(error) => crate::web::Error::Dom(error),
            IdbObjectStoreCreateIndexError::InvalidAccess(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbObjectStoreDeleteIndex` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbObjectStoreDeleteIndexError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<IdbObjectStoreDeleteIndexError> for crate::web::Error {
    fn from(error: IdbObjectStoreDeleteIndexError) -> Self {
        match error {
            IdbObjectStoreDeleteIndexError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbObjectStoreDeleteIndexError::TransactionInactive(error) => {
                crate::web::Error::Dom(error)
            }
            IdbObjectStoreDeleteIndexError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}
