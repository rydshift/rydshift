// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `IdbIndexSetName` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbIndexSetNameError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "ConstraintError"))]
    Constraint(DomException),
}

impl From<IdbIndexSetNameError> for crate::web::Error {
    fn from(error: IdbIndexSetNameError) -> Self {
        match error {
            IdbIndexSetNameError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbIndexSetNameError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbIndexSetNameError::Constraint(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbIndexGet` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbIndexGetError {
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

impl From<IdbIndexGetError> for crate::web::Error {
    fn from(error: IdbIndexGetError) -> Self {
        match error {
            IdbIndexGetError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbIndexGetError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbIndexGetError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbIndexGetKey` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbIndexGetKeyError {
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

impl From<IdbIndexGetKeyError> for crate::web::Error {
    fn from(error: IdbIndexGetKeyError) -> Self {
        match error {
            IdbIndexGetKeyError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbIndexGetKeyError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbIndexGetKeyError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbIndexGetAll` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbIndexGetAllError {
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

impl From<IdbIndexGetAllError> for crate::web::Error {
    fn from(error: IdbIndexGetAllError) -> Self {
        match error {
            IdbIndexGetAllError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbIndexGetAllError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbIndexGetAllError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbIndexGetAllKeys` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbIndexGetAllKeysError {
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

impl From<IdbIndexGetAllKeysError> for crate::web::Error {
    fn from(error: IdbIndexGetAllKeysError) -> Self {
        match error {
            IdbIndexGetAllKeysError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbIndexGetAllKeysError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbIndexGetAllKeysError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbIndexGetAllRecords` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbIndexGetAllRecordsError {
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

impl From<IdbIndexGetAllRecordsError> for crate::web::Error {
    fn from(error: IdbIndexGetAllRecordsError) -> Self {
        match error {
            IdbIndexGetAllRecordsError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbIndexGetAllRecordsError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbIndexGetAllRecordsError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbIndexCount` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbIndexCountError {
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

impl From<IdbIndexCountError> for crate::web::Error {
    fn from(error: IdbIndexCountError) -> Self {
        match error {
            IdbIndexCountError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbIndexCountError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbIndexCountError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbIndexOpenCursor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbIndexOpenCursorError {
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

impl From<IdbIndexOpenCursorError> for crate::web::Error {
    fn from(error: IdbIndexOpenCursorError) -> Self {
        match error {
            IdbIndexOpenCursorError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbIndexOpenCursorError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbIndexOpenCursorError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbIndexOpenKeyCursor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbIndexOpenKeyCursorError {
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

impl From<IdbIndexOpenKeyCursorError> for crate::web::Error {
    fn from(error: IdbIndexOpenKeyCursorError) -> Self {
        match error {
            IdbIndexOpenKeyCursorError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbIndexOpenKeyCursorError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbIndexOpenKeyCursorError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}
