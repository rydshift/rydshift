// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `ElementAppend` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ElementAppendError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementAppendError> for crate::web::Error {
    fn from(error: ElementAppendError) -> Self {
        match error {
            ElementAppendError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            ElementAppendError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ElementReplaceChildren` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ElementReplaceChildrenError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementReplaceChildrenError> for crate::web::Error {
    fn from(error: ElementReplaceChildrenError) -> Self {
        match error {
            ElementReplaceChildrenError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            ElementReplaceChildrenError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ElementMoveBefore` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ElementMoveBeforeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementMoveBeforeError> for crate::web::Error {
    fn from(error: ElementMoveBeforeError) -> Self {
        match error {
            ElementMoveBeforeError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            ElementMoveBeforeError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ElementBefore` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ElementBeforeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementBeforeError> for crate::web::Error {
    fn from(error: ElementBeforeError) -> Self {
        match error {
            ElementBeforeError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            ElementBeforeError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ElementAfter` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ElementAfterError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementAfterError> for crate::web::Error {
    fn from(error: ElementAfterError) -> Self {
        match error {
            ElementAfterError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            ElementAfterError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ElementReplaceWith` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ElementReplaceWithError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementReplaceWithError> for crate::web::Error {
    fn from(error: ElementReplaceWithError) -> Self {
        match error {
            ElementReplaceWithError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            ElementReplaceWithError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `CharacterDataBefore` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CharacterDataBeforeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<CharacterDataBeforeError> for crate::web::Error {
    fn from(error: CharacterDataBeforeError) -> Self {
        match error {
            CharacterDataBeforeError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            CharacterDataBeforeError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `CharacterDataAfter` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CharacterDataAfterError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<CharacterDataAfterError> for crate::web::Error {
    fn from(error: CharacterDataAfterError) -> Self {
        match error {
            CharacterDataAfterError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            CharacterDataAfterError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `CharacterDataReplaceWith` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CharacterDataReplaceWithError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<CharacterDataReplaceWithError> for crate::web::Error {
    fn from(error: CharacterDataReplaceWithError) -> Self {
        match error {
            CharacterDataReplaceWithError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            CharacterDataReplaceWithError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ProcessingInstructionSetAttribute` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ProcessingInstructionSetAttributeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<ProcessingInstructionSetAttributeError> for crate::web::Error {
    fn from(error: ProcessingInstructionSetAttributeError) -> Self {
        match error {
            ProcessingInstructionSetAttributeError::InvalidCharacter(error) => {
                crate::web::Error::Dom(error)
            }
            ProcessingInstructionSetAttributeError::IndexSize(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}
