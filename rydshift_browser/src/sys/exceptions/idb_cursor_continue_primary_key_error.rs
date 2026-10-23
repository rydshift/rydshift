// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `IdbCursorContinuePrimaryKey` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbCursorContinuePrimaryKeyError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbCursorContinuePrimaryKeyError> for crate::Error {
    fn from(error: IdbCursorContinuePrimaryKeyError) -> Self {
        match error {
            IdbCursorContinuePrimaryKeyError::TransactionInactive(error) => {
                crate::Error::Dom(error)
            }
            IdbCursorContinuePrimaryKeyError::InvalidState(error) => crate::Error::Dom(error),
            IdbCursorContinuePrimaryKeyError::InvalidAccess(error) => crate::Error::Dom(error),
            IdbCursorContinuePrimaryKeyError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbCursorUpdate` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbCursorUpdateError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "ReadOnlyError"))]
    ReadOnly(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<IdbCursorUpdateError> for crate::Error {
    fn from(error: IdbCursorUpdateError) -> Self {
        match error {
            IdbCursorUpdateError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbCursorUpdateError::ReadOnly(error) => crate::Error::Dom(error),
            IdbCursorUpdateError::InvalidState(error) => crate::Error::Dom(error),
            IdbCursorUpdateError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `IdbCursorDelete` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum IdbCursorDeleteError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TransactionInactiveError"))]
    TransactionInactive(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "ReadOnlyError"))]
    ReadOnly(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<IdbCursorDeleteError> for crate::Error {
    fn from(error: IdbCursorDeleteError) -> Self {
        match error {
            IdbCursorDeleteError::TransactionInactive(error) => crate::Error::Dom(error),
            IdbCursorDeleteError::ReadOnly(error) => crate::Error::Dom(error),
            IdbCursorDeleteError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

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

/// What `CrashReportContextSet` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CrashReportContextSetError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
}

impl From<CrashReportContextSetError> for crate::Error {
    fn from(error: CrashReportContextSetError) -> Self {
        match error {
            CrashReportContextSetError::InvalidState(error) => crate::Error::Dom(error),
            CrashReportContextSetError::Type(error) => crate::Error::Js(error),
            CrashReportContextSetError::Range(error) => crate::Error::Js(error),
            CrashReportContextSetError::NotAllowed(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CrashReportContextDelete` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CrashReportContextDeleteError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<CrashReportContextDeleteError> for crate::Error {
    fn from(error: CrashReportContextDeleteError) -> Self {
        match error {
            CrashReportContextDeleteError::InvalidState(error) => crate::Error::Dom(error),
            CrashReportContextDeleteError::Type(error) => crate::Error::Js(error),
            CrashReportContextDeleteError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `CssNumericValueDiv` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssNumericValueDivError {
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<CssNumericValueDivError> for crate::Error {
    fn from(error: CssNumericValueDivError) -> Self {
        match error {
            CssNumericValueDivError::Range(error) => crate::Error::Js(error),
            CssNumericValueDivError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `CssNumericValueTo` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssNumericValueToError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<CssNumericValueToError> for crate::Error {
    fn from(error: CssNumericValueToError) -> Self {
        match error {
            CssNumericValueToError::Syntax(error) => crate::Error::Dom(error),
            CssNumericValueToError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `CssNumericValueToSum` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssNumericValueToSumError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<CssNumericValueToSumError> for crate::Error {
    fn from(error: CssNumericValueToSumError) -> Self {
        match error {
            CssNumericValueToSumError::Syntax(error) => crate::Error::Dom(error),
            CssNumericValueToSumError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `CssMathSumConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssMathSumConstructorError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<CssMathSumConstructorError> for crate::Error {
    fn from(error: CssMathSumConstructorError) -> Self {
        match error {
            CssMathSumConstructorError::Syntax(error) => crate::Error::Dom(error),
            CssMathSumConstructorError::Type(error) => crate::Error::Js(error),
        }
    }
}
