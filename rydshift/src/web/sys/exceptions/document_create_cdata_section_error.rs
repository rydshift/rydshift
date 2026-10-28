// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `DocumentCreateCdataSection` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentCreateCdataSectionError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DocumentCreateCdataSectionError> for crate::web::Error {
    fn from(error: DocumentCreateCdataSectionError) -> Self {
        match error {
            DocumentCreateCdataSectionError::NotSupported(error) => crate::web::Error::Dom(error),
            DocumentCreateCdataSectionError::InvalidCharacter(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `DocumentImportNode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentImportNodeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentImportNodeError> for crate::web::Error {
    fn from(error: DocumentImportNodeError) -> Self {
        match error {
            DocumentImportNodeError::NotSupported(error) => crate::web::Error::Dom(error),
            DocumentImportNodeError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentImportNodeError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentAdoptNode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentAdoptNodeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
}

impl From<DocumentAdoptNodeError> for crate::web::Error {
    fn from(error: DocumentAdoptNodeError) -> Self {
        match error {
            DocumentAdoptNodeError::NotSupported(error) => crate::web::Error::Dom(error),
            DocumentAdoptNodeError::HierarchyRequest(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentCreateAttributeNs` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentCreateAttributeNsError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NamespaceError"))]
    Namespace(DomException),
}

impl From<DocumentCreateAttributeNsError> for crate::web::Error {
    fn from(error: DocumentCreateAttributeNsError) -> Self {
        match error {
            DocumentCreateAttributeNsError::InvalidCharacter(error) => {
                crate::web::Error::Dom(error)
            }
            DocumentCreateAttributeNsError::Namespace(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentSetBody` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentSetBodyError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentSetBodyError> for crate::web::Error {
    fn from(error: DocumentSetBodyError) -> Self {
        match error {
            DocumentSetBodyError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentSetBodyError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentPrepend` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentPrependError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentPrependError> for crate::web::Error {
    fn from(error: DocumentPrependError) -> Self {
        match error {
            DocumentPrependError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentPrependError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentAppend` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentAppendError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentAppendError> for crate::web::Error {
    fn from(error: DocumentAppendError) -> Self {
        match error {
            DocumentAppendError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentAppendError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentReplaceChildren` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentReplaceChildrenError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentReplaceChildrenError> for crate::web::Error {
    fn from(error: DocumentReplaceChildrenError) -> Self {
        match error {
            DocumentReplaceChildrenError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentReplaceChildrenError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentMoveBefore` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentMoveBeforeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentMoveBeforeError> for crate::web::Error {
    fn from(error: DocumentMoveBeforeError) -> Self {
        match error {
            DocumentMoveBeforeError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentMoveBeforeError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DomImplementationCreateDocument` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DomImplementationCreateDocumentError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NamespaceError"))]
    Namespace(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DomImplementationCreateDocumentError> for crate::web::Error {
    fn from(error: DomImplementationCreateDocumentError) -> Self {
        match error {
            DomImplementationCreateDocumentError::InvalidCharacter(error) => {
                crate::web::Error::Dom(error)
            }
            DomImplementationCreateDocumentError::Namespace(error) => crate::web::Error::Dom(error),
            DomImplementationCreateDocumentError::NotSupported(error) => {
                crate::web::Error::Dom(error)
            }
            DomImplementationCreateDocumentError::HierarchyRequest(error) => {
                crate::web::Error::Dom(error)
            }
            DomImplementationCreateDocumentError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}
