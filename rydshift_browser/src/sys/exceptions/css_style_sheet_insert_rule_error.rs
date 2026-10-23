// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `CssStyleSheetInsertRule` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssStyleSheetInsertRuleError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetInsertRuleError> for crate::Error {
    fn from(error: CssStyleSheetInsertRuleError) -> Self {
        match error {
            CssStyleSheetInsertRuleError::Security(error) => crate::Error::Dom(error),
            CssStyleSheetInsertRuleError::NotAllowed(error) => crate::Error::Dom(error),
            CssStyleSheetInsertRuleError::Syntax(error) => crate::Error::Dom(error),
            CssStyleSheetInsertRuleError::IndexSize(error) => crate::Error::Dom(error),
            CssStyleSheetInsertRuleError::HierarchyRequest(error) => crate::Error::Dom(error),
            CssStyleSheetInsertRuleError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CssStyleSheetDeleteRule` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssStyleSheetDeleteRuleError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetDeleteRuleError> for crate::Error {
    fn from(error: CssStyleSheetDeleteRuleError) -> Self {
        match error {
            CssStyleSheetDeleteRuleError::Security(error) => crate::Error::Dom(error),
            CssStyleSheetDeleteRuleError::NotAllowed(error) => crate::Error::Dom(error),
            CssStyleSheetDeleteRuleError::IndexSize(error) => crate::Error::Dom(error),
            CssStyleSheetDeleteRuleError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CssStyleSheetReplace` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssStyleSheetReplaceError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetReplaceError> for crate::Error {
    fn from(error: CssStyleSheetReplaceError) -> Self {
        match error {
            CssStyleSheetReplaceError::NotAllowed(error) => crate::Error::Dom(error),
            CssStyleSheetReplaceError::IndexSize(error) => crate::Error::Dom(error),
            CssStyleSheetReplaceError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CssStyleSheetAddRule` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssStyleSheetAddRuleError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetAddRuleError> for crate::Error {
    fn from(error: CssStyleSheetAddRuleError) -> Self {
        match error {
            CssStyleSheetAddRuleError::Security(error) => crate::Error::Dom(error),
            CssStyleSheetAddRuleError::NotAllowed(error) => crate::Error::Dom(error),
            CssStyleSheetAddRuleError::Syntax(error) => crate::Error::Dom(error),
            CssStyleSheetAddRuleError::IndexSize(error) => crate::Error::Dom(error),
            CssStyleSheetAddRuleError::HierarchyRequest(error) => crate::Error::Dom(error),
            CssStyleSheetAddRuleError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `NodeCloneNode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum NodeCloneNodeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<NodeCloneNodeError> for crate::Error {
    fn from(error: NodeCloneNodeError) -> Self {
        match error {
            NodeCloneNodeError::NotSupported(error) => crate::Error::Dom(error),
            NodeCloneNodeError::HierarchyRequest(error) => crate::Error::Dom(error),
            NodeCloneNodeError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentCreateElement` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentCreateElementError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<DocumentCreateElementError> for crate::Error {
    fn from(error: DocumentCreateElementError) -> Self {
        match error {
            DocumentCreateElementError::InvalidCharacter(error) => crate::Error::Dom(error),
            DocumentCreateElementError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentCreateCdataSection` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentCreateCdataSectionError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DocumentCreateCdataSectionError> for crate::Error {
    fn from(error: DocumentCreateCdataSectionError) -> Self {
        match error {
            DocumentCreateCdataSectionError::NotSupported(error) => crate::Error::Dom(error),
            DocumentCreateCdataSectionError::InvalidCharacter(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentImportNode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentImportNodeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentImportNodeError> for crate::Error {
    fn from(error: DocumentImportNodeError) -> Self {
        match error {
            DocumentImportNodeError::NotSupported(error) => crate::Error::Dom(error),
            DocumentImportNodeError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentImportNodeError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentAdoptNode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentAdoptNodeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
}

impl From<DocumentAdoptNodeError> for crate::Error {
    fn from(error: DocumentAdoptNodeError) -> Self {
        match error {
            DocumentAdoptNodeError::NotSupported(error) => crate::Error::Dom(error),
            DocumentAdoptNodeError::HierarchyRequest(error) => crate::Error::Dom(error),
        }
    }
}
