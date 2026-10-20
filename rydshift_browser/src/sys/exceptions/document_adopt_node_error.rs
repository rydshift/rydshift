// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// What `DocumentCreateAttributeNs` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentCreateAttributeNsError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NamespaceError"))]
    Namespace(DomException),
}

impl From<DocumentCreateAttributeNsError> for crate::Error {
    fn from(error: DocumentCreateAttributeNsError) -> Self {
        match error {
            DocumentCreateAttributeNsError::InvalidCharacter(error) => crate::Error::Dom(error),
            DocumentCreateAttributeNsError::Namespace(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentSetBody` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentSetBodyError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentSetBodyError> for crate::Error {
    fn from(error: DocumentSetBodyError) -> Self {
        match error {
            DocumentSetBodyError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentSetBodyError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentPrepend` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentPrependError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentPrependError> for crate::Error {
    fn from(error: DocumentPrependError) -> Self {
        match error {
            DocumentPrependError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentPrependError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentAppend` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentAppendError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentAppendError> for crate::Error {
    fn from(error: DocumentAppendError) -> Self {
        match error {
            DocumentAppendError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentAppendError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentReplaceChildren` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentReplaceChildrenError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentReplaceChildrenError> for crate::Error {
    fn from(error: DocumentReplaceChildrenError) -> Self {
        match error {
            DocumentReplaceChildrenError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentReplaceChildrenError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentMoveBefore` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentMoveBeforeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentMoveBeforeError> for crate::Error {
    fn from(error: DocumentMoveBeforeError) -> Self {
        match error {
            DocumentMoveBeforeError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentMoveBeforeError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DomImplementationCreateDocument` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DomImplementationCreateDocumentError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NamespaceError"))]
    Namespace(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DomImplementationCreateDocumentError> for crate::Error {
    fn from(error: DomImplementationCreateDocumentError) -> Self {
        match error {
            DomImplementationCreateDocumentError::InvalidCharacter(error) => {
                crate::Error::Dom(error)
            }
            DomImplementationCreateDocumentError::Namespace(error) => crate::Error::Dom(error),
            DomImplementationCreateDocumentError::NotSupported(error) => crate::Error::Dom(error),
            DomImplementationCreateDocumentError::HierarchyRequest(error) => {
                crate::Error::Dom(error)
            }
            DomImplementationCreateDocumentError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DomImplementationCreateHtmlDocument` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DomImplementationCreateHtmlDocumentError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DomImplementationCreateHtmlDocumentError> for crate::Error {
    fn from(error: DomImplementationCreateHtmlDocumentError) -> Self {
        match error {
            DomImplementationCreateHtmlDocumentError::HierarchyRequest(error) => {
                crate::Error::Dom(error)
            }
            DomImplementationCreateHtmlDocumentError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentTypeBefore` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentTypeBeforeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentTypeBeforeError> for crate::Error {
    fn from(error: DocumentTypeBeforeError) -> Self {
        match error {
            DocumentTypeBeforeError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentTypeBeforeError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}
