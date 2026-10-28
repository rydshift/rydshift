// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `FileSystemSyncAccessHandleRead` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum FileSystemSyncAccessHandleReadError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<FileSystemSyncAccessHandleReadError> for crate::web::Error {
    fn from(error: FileSystemSyncAccessHandleReadError) -> Self {
        match error {
            FileSystemSyncAccessHandleReadError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            FileSystemSyncAccessHandleReadError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `FileSystemSyncAccessHandleWrite` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum FileSystemSyncAccessHandleWriteError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "QuotaExceededError"))]
    QuotaExceededErrorException(DomException),
}

impl From<FileSystemSyncAccessHandleWriteError> for crate::web::Error {
    fn from(error: FileSystemSyncAccessHandleWriteError) -> Self {
        match error {
            FileSystemSyncAccessHandleWriteError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            FileSystemSyncAccessHandleWriteError::Type(error) => crate::web::Error::Js(error),
            FileSystemSyncAccessHandleWriteError::QuotaExceededErrorException(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `FileSystemSyncAccessHandleTruncate` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum FileSystemSyncAccessHandleTruncateError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "QuotaExceededError"))]
    QuotaExceededErrorException(DomException),
}

impl From<FileSystemSyncAccessHandleTruncateError> for crate::web::Error {
    fn from(error: FileSystemSyncAccessHandleTruncateError) -> Self {
        match error {
            FileSystemSyncAccessHandleTruncateError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            FileSystemSyncAccessHandleTruncateError::Type(error) => crate::web::Error::Js(error),
            FileSystemSyncAccessHandleTruncateError::QuotaExceededErrorException(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `DomMatrixReadOnlyConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DomMatrixReadOnlyConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<DomMatrixReadOnlyConstructorError> for crate::web::Error {
    fn from(error: DomMatrixReadOnlyConstructorError) -> Self {
        match error {
            DomMatrixReadOnlyConstructorError::Type(error) => crate::web::Error::Js(error),
            DomMatrixReadOnlyConstructorError::Syntax(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlOptionsCollectionSetLength` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlOptionsCollectionSetLengthError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<HtmlOptionsCollectionSetLengthError> for crate::web::Error {
    fn from(error: HtmlOptionsCollectionSetLengthError) -> Self {
        match error {
            HtmlOptionsCollectionSetLengthError::HierarchyRequest(error) => {
                crate::web::Error::Dom(error)
            }
            HtmlOptionsCollectionSetLengthError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlOptionsCollectionAdd` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlOptionsCollectionAddError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<HtmlOptionsCollectionAddError> for crate::web::Error {
    fn from(error: HtmlOptionsCollectionAddError) -> Self {
        match error {
            HtmlOptionsCollectionAddError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            HtmlOptionsCollectionAddError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlElementSetOuterText` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlElementSetOuterTextError {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(dom_exception = "NoModificationAllowedError")
    )]
    NoModificationAllowed(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<HtmlElementSetOuterTextError> for crate::web::Error {
    fn from(error: HtmlElementSetOuterTextError) -> Self {
        match error {
            HtmlElementSetOuterTextError::NoModificationAllowed(error) => {
                crate::web::Error::Dom(error)
            }
            HtmlElementSetOuterTextError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            HtmlElementSetOuterTextError::NotFound(error) => crate::web::Error::Dom(error),
            HtmlElementSetOuterTextError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlElementShowPopover` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlElementShowPopoverError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<HtmlElementShowPopoverError> for crate::web::Error {
    fn from(error: HtmlElementShowPopoverError) -> Self {
        match error {
            HtmlElementShowPopoverError::InvalidState(error) => crate::web::Error::Dom(error),
            HtmlElementShowPopoverError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlElementTogglePopover` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlElementTogglePopoverError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<HtmlElementTogglePopoverError> for crate::web::Error {
    fn from(error: HtmlElementTogglePopoverError) -> Self {
        match error {
            HtmlElementTogglePopoverError::InvalidState(error) => crate::web::Error::Dom(error),
            HtmlElementTogglePopoverError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}
