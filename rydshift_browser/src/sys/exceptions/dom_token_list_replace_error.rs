// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `DomTokenListReplace` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DomTokenListReplaceError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DomTokenListReplaceError> for crate::Error {
    fn from(error: DomTokenListReplaceError) -> Self {
        match error {
            DomTokenListReplaceError::Syntax(error) => crate::Error::Dom(error),
            DomTokenListReplaceError::InvalidCharacter(error) => crate::Error::Dom(error),
        }
    }
}

/// What `FenceSetReportEventDataForAutomaticBeacons` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FenceSetReportEventDataForAutomaticBeaconsError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<FenceSetReportEventDataForAutomaticBeaconsError> for crate::Error {
    fn from(error: FenceSetReportEventDataForAutomaticBeaconsError) -> Self {
        match error {
            FenceSetReportEventDataForAutomaticBeaconsError::Security(error) => {
                crate::Error::Dom(error)
            }
            FenceSetReportEventDataForAutomaticBeaconsError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `FenceGetNestedConfigs` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FenceGetNestedConfigsError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<FenceGetNestedConfigsError> for crate::Error {
    fn from(error: FenceGetNestedConfigsError) -> Self {
        match error {
            FenceGetNestedConfigsError::Type(error) => crate::Error::Js(error),
            FenceGetNestedConfigsError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ResponseConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ResponseConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ResponseConstructorError> for crate::Error {
    fn from(error: ResponseConstructorError) -> Self {
        match error {
            ResponseConstructorError::Type(error) => crate::Error::Js(error),
            ResponseConstructorError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ResponseRedirect` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ResponseRedirectError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ResponseRedirectError> for crate::Error {
    fn from(error: ResponseRedirectError) -> Self {
        match error {
            ResponseRedirectError::Type(error) => crate::Error::Js(error),
            ResponseRedirectError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ResponseJson` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ResponseJsonError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ResponseJsonError> for crate::Error {
    fn from(error: ResponseJsonError) -> Self {
        match error {
            ResponseJsonError::Type(error) => crate::Error::Js(error),
            ResponseJsonError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `FileSystemSyncAccessHandleRead` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FileSystemSyncAccessHandleReadError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<FileSystemSyncAccessHandleReadError> for crate::Error {
    fn from(error: FileSystemSyncAccessHandleReadError) -> Self {
        match error {
            FileSystemSyncAccessHandleReadError::InvalidState(error) => crate::Error::Dom(error),
            FileSystemSyncAccessHandleReadError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `FileSystemSyncAccessHandleWrite` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FileSystemSyncAccessHandleWriteError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "QuotaExceededError"))]
    QuotaExceededErrorException(DomException),
}

impl From<FileSystemSyncAccessHandleWriteError> for crate::Error {
    fn from(error: FileSystemSyncAccessHandleWriteError) -> Self {
        match error {
            FileSystemSyncAccessHandleWriteError::InvalidState(error) => crate::Error::Dom(error),
            FileSystemSyncAccessHandleWriteError::Type(error) => crate::Error::Js(error),
            FileSystemSyncAccessHandleWriteError::QuotaExceededErrorException(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `FileSystemSyncAccessHandleTruncate` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FileSystemSyncAccessHandleTruncateError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "QuotaExceededError"))]
    QuotaExceededErrorException(DomException),
}

impl From<FileSystemSyncAccessHandleTruncateError> for crate::Error {
    fn from(error: FileSystemSyncAccessHandleTruncateError) -> Self {
        match error {
            FileSystemSyncAccessHandleTruncateError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            FileSystemSyncAccessHandleTruncateError::Type(error) => crate::Error::Js(error),
            FileSystemSyncAccessHandleTruncateError::QuotaExceededErrorException(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `DomMatrixReadOnlyConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DomMatrixReadOnlyConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<DomMatrixReadOnlyConstructorError> for crate::Error {
    fn from(error: DomMatrixReadOnlyConstructorError) -> Self {
        match error {
            DomMatrixReadOnlyConstructorError::Type(error) => crate::Error::Js(error),
            DomMatrixReadOnlyConstructorError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}
