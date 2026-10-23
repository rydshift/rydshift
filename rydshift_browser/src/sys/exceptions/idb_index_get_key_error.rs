// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `IdbIndexGetKey` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbIndexGetKeyError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbIndexGetKeyError> for crate::Error {
    fn from(error: IdbIndexGetKeyError) -> Self {
        match error {
            IdbIndexGetKeyError::InvalidState(error) => crate::Error::Dom(error),
            IdbIndexGetKeyError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbIndexGetKeyError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbIndexGetAll` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbIndexGetAllError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbIndexGetAllError> for crate::Error {
    fn from(error: IdbIndexGetAllError) -> Self {
        match error {
            IdbIndexGetAllError::InvalidState(error) => crate::Error::Dom(error),
            IdbIndexGetAllError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbIndexGetAllError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbIndexGetAllKeys` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbIndexGetAllKeysError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbIndexGetAllKeysError> for crate::Error {
    fn from(error: IdbIndexGetAllKeysError) -> Self {
        match error {
            IdbIndexGetAllKeysError::InvalidState(error) => crate::Error::Dom(error),
            IdbIndexGetAllKeysError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbIndexGetAllKeysError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbIndexGetAllRecords` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbIndexGetAllRecordsError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbIndexGetAllRecordsError> for crate::Error {
    fn from(error: IdbIndexGetAllRecordsError) -> Self {
        match error {
            IdbIndexGetAllRecordsError::InvalidState(error) => crate::Error::Dom(error),
            IdbIndexGetAllRecordsError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbIndexGetAllRecordsError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbIndexCount` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbIndexCountError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbIndexCountError> for crate::Error {
    fn from(error: IdbIndexCountError) -> Self {
        match error {
            IdbIndexCountError::InvalidState(error) => crate::Error::Dom(error),
            IdbIndexCountError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbIndexCountError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbIndexOpenCursor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbIndexOpenCursorError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbIndexOpenCursorError> for crate::Error {
    fn from(error: IdbIndexOpenCursorError) -> Self {
        match error {
            IdbIndexOpenCursorError::InvalidState(error) => crate::Error::Dom(error),
            IdbIndexOpenCursorError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbIndexOpenCursorError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbIndexOpenKeyCursor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbIndexOpenKeyCursorError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbIndexOpenKeyCursorError> for crate::Error {
    fn from(error: IdbIndexOpenKeyCursorError) -> Self {
        match error {
            IdbIndexOpenKeyCursorError::InvalidState(error) => crate::Error::Dom(error),
            IdbIndexOpenKeyCursorError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbIndexOpenKeyCursorError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbCursorAdvance` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbCursorAdvanceError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<IdbCursorAdvanceError> for crate::Error {
    fn from(error: IdbCursorAdvanceError) -> Self {
        match error {
            IdbCursorAdvanceError::Type(error) => crate::Error::Js(error),
            IdbCursorAdvanceError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbCursorAdvanceError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbCursorContinue` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbCursorContinueError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbCursorContinueError> for crate::Error {
    fn from(error: IdbCursorContinueError) -> Self {
        match error {
            IdbCursorContinueError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbCursorContinueError::InvalidState(error) => crate::Error::Dom(error),
            IdbCursorContinueError::Data(error) => crate::Error::Dom(error),
        }
    }
}
