// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `DomImplementationCreateHtmlDocument` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DomImplementationCreateHtmlDocumentError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DomImplementationCreateHtmlDocumentError> for crate::web::Error {
    fn from(error: DomImplementationCreateHtmlDocumentError) -> Self {
        match error {
            DomImplementationCreateHtmlDocumentError::HierarchyRequest(error) => {
                crate::web::Error::Dom(error)
            }
            DomImplementationCreateHtmlDocumentError::NotFound(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `DocumentTypeBefore` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentTypeBeforeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentTypeBeforeError> for crate::web::Error {
    fn from(error: DocumentTypeBeforeError) -> Self {
        match error {
            DocumentTypeBeforeError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentTypeBeforeError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentTypeAfter` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentTypeAfterError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentTypeAfterError> for crate::web::Error {
    fn from(error: DocumentTypeAfterError) -> Self {
        match error {
            DocumentTypeAfterError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentTypeAfterError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentTypeReplaceWith` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentTypeReplaceWithError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentTypeReplaceWithError> for crate::web::Error {
    fn from(error: DocumentTypeReplaceWithError) -> Self {
        match error {
            DocumentTypeReplaceWithError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentTypeReplaceWithError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentFragmentPrepend` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentFragmentPrependError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentFragmentPrependError> for crate::web::Error {
    fn from(error: DocumentFragmentPrependError) -> Self {
        match error {
            DocumentFragmentPrependError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentFragmentPrependError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentFragmentAppend` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentFragmentAppendError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentFragmentAppendError> for crate::web::Error {
    fn from(error: DocumentFragmentAppendError) -> Self {
        match error {
            DocumentFragmentAppendError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            DocumentFragmentAppendError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentFragmentReplaceChildren` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentFragmentReplaceChildrenError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentFragmentReplaceChildrenError> for crate::web::Error {
    fn from(error: DocumentFragmentReplaceChildrenError) -> Self {
        match error {
            DocumentFragmentReplaceChildrenError::HierarchyRequest(error) => {
                crate::web::Error::Dom(error)
            }
            DocumentFragmentReplaceChildrenError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentFragmentMoveBefore` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentFragmentMoveBeforeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentFragmentMoveBeforeError> for crate::web::Error {
    fn from(error: DocumentFragmentMoveBeforeError) -> Self {
        match error {
            DocumentFragmentMoveBeforeError::HierarchyRequest(error) => {
                crate::web::Error::Dom(error)
            }
            DocumentFragmentMoveBeforeError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ElementInsertAdjacentText` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ElementInsertAdjacentTextError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<ElementInsertAdjacentTextError> for crate::web::Error {
    fn from(error: ElementInsertAdjacentTextError) -> Self {
        match error {
            ElementInsertAdjacentTextError::HierarchyRequest(error) => {
                crate::web::Error::Dom(error)
            }
            ElementInsertAdjacentTextError::NotFound(error) => crate::web::Error::Dom(error),
            ElementInsertAdjacentTextError::Syntax(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ElementPrepend` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ElementPrependError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementPrependError> for crate::web::Error {
    fn from(error: ElementPrependError) -> Self {
        match error {
            ElementPrependError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            ElementPrependError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}
