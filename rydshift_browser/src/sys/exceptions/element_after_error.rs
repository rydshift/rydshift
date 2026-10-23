// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `ElementAfter` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ElementAfterError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementAfterError> for crate::Error {
    fn from(error: ElementAfterError) -> Self {
        match error {
            ElementAfterError::HierarchyRequest(error) => crate::Error::Dom(error),
            ElementAfterError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ElementReplaceWith` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ElementReplaceWithError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementReplaceWithError> for crate::Error {
    fn from(error: ElementReplaceWithError) -> Self {
        match error {
            ElementReplaceWithError::HierarchyRequest(error) => crate::Error::Dom(error),
            ElementReplaceWithError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CharacterDataBefore` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CharacterDataBeforeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<CharacterDataBeforeError> for crate::Error {
    fn from(error: CharacterDataBeforeError) -> Self {
        match error {
            CharacterDataBeforeError::HierarchyRequest(error) => crate::Error::Dom(error),
            CharacterDataBeforeError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CharacterDataAfter` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CharacterDataAfterError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<CharacterDataAfterError> for crate::Error {
    fn from(error: CharacterDataAfterError) -> Self {
        match error {
            CharacterDataAfterError::HierarchyRequest(error) => crate::Error::Dom(error),
            CharacterDataAfterError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CharacterDataReplaceWith` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CharacterDataReplaceWithError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<CharacterDataReplaceWithError> for crate::Error {
    fn from(error: CharacterDataReplaceWithError) -> Self {
        match error {
            CharacterDataReplaceWithError::HierarchyRequest(error) => crate::Error::Dom(error),
            CharacterDataReplaceWithError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ProcessingInstructionSetAttribute` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ProcessingInstructionSetAttributeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<ProcessingInstructionSetAttributeError> for crate::Error {
    fn from(error: ProcessingInstructionSetAttributeError) -> Self {
        match error {
            ProcessingInstructionSetAttributeError::InvalidCharacter(error) => {
                crate::Error::Dom(error)
            }
            ProcessingInstructionSetAttributeError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ProcessingInstructionToggleAttribute` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ProcessingInstructionToggleAttributeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<ProcessingInstructionToggleAttributeError> for crate::Error {
    fn from(error: ProcessingInstructionToggleAttributeError) -> Self {
        match error {
            ProcessingInstructionToggleAttributeError::InvalidCharacter(error) => {
                crate::Error::Dom(error)
            }
            ProcessingInstructionToggleAttributeError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RangeSetStartBefore` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RangeSetStartBeforeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeSetStartBeforeError> for crate::Error {
    fn from(error: RangeSetStartBeforeError) -> Self {
        match error {
            RangeSetStartBeforeError::InvalidNodeType(error) => crate::Error::Dom(error),
            RangeSetStartBeforeError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RangeSetStartAfter` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RangeSetStartAfterError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeSetStartAfterError> for crate::Error {
    fn from(error: RangeSetStartAfterError) -> Self {
        match error {
            RangeSetStartAfterError::InvalidNodeType(error) => crate::Error::Dom(error),
            RangeSetStartAfterError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RangeSetEndBefore` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RangeSetEndBeforeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeSetEndBeforeError> for crate::Error {
    fn from(error: RangeSetEndBeforeError) -> Self {
        match error {
            RangeSetEndBeforeError::InvalidNodeType(error) => crate::Error::Dom(error),
            RangeSetEndBeforeError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RangeSetEndAfter` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RangeSetEndAfterError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeSetEndAfterError> for crate::Error {
    fn from(error: RangeSetEndAfterError) -> Self {
        match error {
            RangeSetEndAfterError::InvalidNodeType(error) => crate::Error::Dom(error),
            RangeSetEndAfterError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}
