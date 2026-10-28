// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `IdbCursorAdvance` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbCursorAdvanceError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<IdbCursorAdvanceError> for crate::web::Error {
    fn from(error: IdbCursorAdvanceError) -> Self {
        match error {
            IdbCursorAdvanceError::Type(error) => crate::web::Error::Js(error),
            IdbCursorAdvanceError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbCursorAdvanceError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbCursorContinue` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbCursorContinueError {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbCursorContinueError> for crate::web::Error {
    fn from(error: IdbCursorContinueError) -> Self {
        match error {
            IdbCursorContinueError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbCursorContinueError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbCursorContinueError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbCursorContinuePrimaryKey` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbCursorContinuePrimaryKeyError {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbCursorContinuePrimaryKeyError> for crate::web::Error {
    fn from(error: IdbCursorContinuePrimaryKeyError) -> Self {
        match error {
            IdbCursorContinuePrimaryKeyError::TransactionInactive(error) => {
                crate::web::Error::Dom(error)
            }
            IdbCursorContinuePrimaryKeyError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbCursorContinuePrimaryKeyError::InvalidAccess(error) => crate::web::Error::Dom(error),
            IdbCursorContinuePrimaryKeyError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbCursorUpdate` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbCursorUpdateError {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "ReadOnlyError"))]
    ReadOnly(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbCursorUpdateError> for crate::web::Error {
    fn from(error: IdbCursorUpdateError) -> Self {
        match error {
            IdbCursorUpdateError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbCursorUpdateError::ReadOnly(error) => crate::web::Error::Dom(error),
            IdbCursorUpdateError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbCursorUpdateError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbCursorDelete` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbCursorDeleteError {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "TransactionInactiveError")
    )]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "ReadOnlyError"))]
    ReadOnly(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<IdbCursorDeleteError> for crate::web::Error {
    fn from(error: IdbCursorDeleteError) -> Self {
        match error {
            IdbCursorDeleteError::TransactionInactive(error) => crate::web::Error::Dom(error),
            IdbCursorDeleteError::ReadOnly(error) => crate::web::Error::Dom(error),
            IdbCursorDeleteError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `IdbTransactionObjectStore` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum IdbTransactionObjectStoreError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<IdbTransactionObjectStoreError> for crate::web::Error {
    fn from(error: IdbTransactionObjectStoreError) -> Self {
        match error {
            IdbTransactionObjectStoreError::InvalidState(error) => crate::web::Error::Dom(error),
            IdbTransactionObjectStoreError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `CrashReportContextSet` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CrashReportContextSetError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
}

impl From<CrashReportContextSetError> for crate::web::Error {
    fn from(error: CrashReportContextSetError) -> Self {
        match error {
            CrashReportContextSetError::InvalidState(error) => crate::web::Error::Dom(error),
            CrashReportContextSetError::Type(error) => crate::web::Error::Js(error),
            CrashReportContextSetError::Range(error) => crate::web::Error::Js(error),
            CrashReportContextSetError::NotAllowed(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `CrashReportContextDelete` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CrashReportContextDeleteError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<CrashReportContextDeleteError> for crate::web::Error {
    fn from(error: CrashReportContextDeleteError) -> Self {
        match error {
            CrashReportContextDeleteError::InvalidState(error) => crate::web::Error::Dom(error),
            CrashReportContextDeleteError::Type(error) => crate::web::Error::Js(error),
            CrashReportContextDeleteError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `CssNumericValueDiv` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CssNumericValueDivError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<CssNumericValueDivError> for crate::web::Error {
    fn from(error: CssNumericValueDivError) -> Self {
        match error {
            CssNumericValueDivError::Range(error) => crate::web::Error::Js(error),
            CssNumericValueDivError::Type(error) => crate::web::Error::Js(error),
        }
    }
}
