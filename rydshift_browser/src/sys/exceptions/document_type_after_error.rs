// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `DocumentTypeAfter` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentTypeAfterError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentTypeAfterError> for crate::Error {
    fn from(error: DocumentTypeAfterError) -> Self {
        match error {
            DocumentTypeAfterError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentTypeAfterError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentTypeReplaceWith` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentTypeReplaceWithError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentTypeReplaceWithError> for crate::Error {
    fn from(error: DocumentTypeReplaceWithError) -> Self {
        match error {
            DocumentTypeReplaceWithError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentTypeReplaceWithError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentFragmentPrepend` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentFragmentPrependError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentFragmentPrependError> for crate::Error {
    fn from(error: DocumentFragmentPrependError) -> Self {
        match error {
            DocumentFragmentPrependError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentFragmentPrependError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentFragmentAppend` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentFragmentAppendError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentFragmentAppendError> for crate::Error {
    fn from(error: DocumentFragmentAppendError) -> Self {
        match error {
            DocumentFragmentAppendError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentFragmentAppendError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentFragmentReplaceChildren` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentFragmentReplaceChildrenError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentFragmentReplaceChildrenError> for crate::Error {
    fn from(error: DocumentFragmentReplaceChildrenError) -> Self {
        match error {
            DocumentFragmentReplaceChildrenError::HierarchyRequest(error) => {
                crate::Error::Dom(error)
            }
            DocumentFragmentReplaceChildrenError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentFragmentMoveBefore` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentFragmentMoveBeforeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentFragmentMoveBeforeError> for crate::Error {
    fn from(error: DocumentFragmentMoveBeforeError) -> Self {
        match error {
            DocumentFragmentMoveBeforeError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentFragmentMoveBeforeError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ElementInsertAdjacentText` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ElementInsertAdjacentTextError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<ElementInsertAdjacentTextError> for crate::Error {
    fn from(error: ElementInsertAdjacentTextError) -> Self {
        match error {
            ElementInsertAdjacentTextError::HierarchyRequest(error) => crate::Error::Dom(error),
            ElementInsertAdjacentTextError::NotFound(error) => crate::Error::Dom(error),
            ElementInsertAdjacentTextError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ElementPrepend` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ElementPrependError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementPrependError> for crate::Error {
    fn from(error: ElementPrependError) -> Self {
        match error {
            ElementPrependError::HierarchyRequest(error) => crate::Error::Dom(error),
            ElementPrependError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ElementAppend` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ElementAppendError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementAppendError> for crate::Error {
    fn from(error: ElementAppendError) -> Self {
        match error {
            ElementAppendError::HierarchyRequest(error) => crate::Error::Dom(error),
            ElementAppendError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ElementReplaceChildren` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ElementReplaceChildrenError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementReplaceChildrenError> for crate::Error {
    fn from(error: ElementReplaceChildrenError) -> Self {
        match error {
            ElementReplaceChildrenError::HierarchyRequest(error) => crate::Error::Dom(error),
            ElementReplaceChildrenError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ElementMoveBefore` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ElementMoveBeforeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementMoveBeforeError> for crate::Error {
    fn from(error: ElementMoveBeforeError) -> Self {
        match error {
            ElementMoveBeforeError::HierarchyRequest(error) => crate::Error::Dom(error),
            ElementMoveBeforeError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}
