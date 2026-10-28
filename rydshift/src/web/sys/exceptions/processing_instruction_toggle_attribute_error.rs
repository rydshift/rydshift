// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `ProcessingInstructionToggleAttribute` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ProcessingInstructionToggleAttributeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<ProcessingInstructionToggleAttributeError> for crate::web::Error {
    fn from(error: ProcessingInstructionToggleAttributeError) -> Self {
        match error {
            ProcessingInstructionToggleAttributeError::InvalidCharacter(error) => {
                crate::web::Error::Dom(error)
            }
            ProcessingInstructionToggleAttributeError::IndexSize(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `RangeSetStartBefore` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RangeSetStartBeforeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeSetStartBeforeError> for crate::web::Error {
    fn from(error: RangeSetStartBeforeError) -> Self {
        match error {
            RangeSetStartBeforeError::InvalidNodeType(error) => crate::web::Error::Dom(error),
            RangeSetStartBeforeError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `RangeSetStartAfter` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RangeSetStartAfterError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeSetStartAfterError> for crate::web::Error {
    fn from(error: RangeSetStartAfterError) -> Self {
        match error {
            RangeSetStartAfterError::InvalidNodeType(error) => crate::web::Error::Dom(error),
            RangeSetStartAfterError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `RangeSetEndBefore` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RangeSetEndBeforeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeSetEndBeforeError> for crate::web::Error {
    fn from(error: RangeSetEndBeforeError) -> Self {
        match error {
            RangeSetEndBeforeError::InvalidNodeType(error) => crate::web::Error::Dom(error),
            RangeSetEndBeforeError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `RangeSetEndAfter` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RangeSetEndAfterError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeSetEndAfterError> for crate::web::Error {
    fn from(error: RangeSetEndAfterError) -> Self {
        match error {
            RangeSetEndAfterError::InvalidNodeType(error) => crate::web::Error::Dom(error),
            RangeSetEndAfterError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `RangeCompareBoundaryPoints` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RangeCompareBoundaryPointsError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "WrongDocumentError"))]
    WrongDocument(DomException),
}

impl From<RangeCompareBoundaryPointsError> for crate::web::Error {
    fn from(error: RangeCompareBoundaryPointsError) -> Self {
        match error {
            RangeCompareBoundaryPointsError::NotSupported(error) => crate::web::Error::Dom(error),
            RangeCompareBoundaryPointsError::WrongDocument(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `RangeSurroundContents` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RangeSurroundContentsError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeSurroundContentsError> for crate::web::Error {
    fn from(error: RangeSurroundContentsError) -> Self {
        match error {
            RangeSurroundContentsError::InvalidState(error) => crate::web::Error::Dom(error),
            RangeSurroundContentsError::InvalidNodeType(error) => crate::web::Error::Dom(error),
            RangeSurroundContentsError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            RangeSurroundContentsError::NotFound(error) => crate::web::Error::Dom(error),
            RangeSurroundContentsError::NotSupported(error) => crate::web::Error::Dom(error),
            RangeSurroundContentsError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `RangeIsPointInRange` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RangeIsPointInRangeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeIsPointInRangeError> for crate::web::Error {
    fn from(error: RangeIsPointInRangeError) -> Self {
        match error {
            RangeIsPointInRangeError::InvalidNodeType(error) => crate::web::Error::Dom(error),
            RangeIsPointInRangeError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `RangeComparePoint` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RangeComparePointError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "WrongDocumentError"))]
    WrongDocument(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeComparePointError> for crate::web::Error {
    fn from(error: RangeComparePointError) -> Self {
        match error {
            RangeComparePointError::WrongDocument(error) => crate::web::Error::Dom(error),
            RangeComparePointError::InvalidNodeType(error) => crate::web::Error::Dom(error),
            RangeComparePointError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `TreeWalkerParentNode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum TreeWalkerParentNodeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<TreeWalkerParentNodeError> for crate::web::Error {
    fn from(error: TreeWalkerParentNodeError) -> Self {
        match error {
            TreeWalkerParentNodeError::InvalidState(error) => crate::web::Error::Dom(error),
            TreeWalkerParentNodeError::Type(error) => crate::web::Error::Js(error),
        }
    }
}
