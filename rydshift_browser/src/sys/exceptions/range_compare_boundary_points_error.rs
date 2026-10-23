// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `RangeCompareBoundaryPoints` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RangeCompareBoundaryPointsError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "WrongDocumentError"))]
    WrongDocument(DomException),
}

impl From<RangeCompareBoundaryPointsError> for crate::Error {
    fn from(error: RangeCompareBoundaryPointsError) -> Self {
        match error {
            RangeCompareBoundaryPointsError::NotSupported(error) => crate::Error::Dom(error),
            RangeCompareBoundaryPointsError::WrongDocument(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RangeSurroundContents` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RangeSurroundContentsError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeSurroundContentsError> for crate::Error {
    fn from(error: RangeSurroundContentsError) -> Self {
        match error {
            RangeSurroundContentsError::InvalidState(error) => crate::Error::Dom(error),
            RangeSurroundContentsError::InvalidNodeType(error) => crate::Error::Dom(error),
            RangeSurroundContentsError::HierarchyRequest(error) => crate::Error::Dom(error),
            RangeSurroundContentsError::NotFound(error) => crate::Error::Dom(error),
            RangeSurroundContentsError::NotSupported(error) => crate::Error::Dom(error),
            RangeSurroundContentsError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RangeIsPointInRange` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RangeIsPointInRangeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeIsPointInRangeError> for crate::Error {
    fn from(error: RangeIsPointInRangeError) -> Self {
        match error {
            RangeIsPointInRangeError::InvalidNodeType(error) => crate::Error::Dom(error),
            RangeIsPointInRangeError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RangeComparePoint` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RangeComparePointError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "WrongDocumentError"))]
    WrongDocument(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<RangeComparePointError> for crate::Error {
    fn from(error: RangeComparePointError) -> Self {
        match error {
            RangeComparePointError::WrongDocument(error) => crate::Error::Dom(error),
            RangeComparePointError::InvalidNodeType(error) => crate::Error::Dom(error),
            RangeComparePointError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `TreeWalkerParentNode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum TreeWalkerParentNodeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<TreeWalkerParentNodeError> for crate::Error {
    fn from(error: TreeWalkerParentNodeError) -> Self {
        match error {
            TreeWalkerParentNodeError::InvalidState(error) => crate::Error::Dom(error),
            TreeWalkerParentNodeError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `TreeWalkerPreviousNode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum TreeWalkerPreviousNodeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<TreeWalkerPreviousNodeError> for crate::Error {
    fn from(error: TreeWalkerPreviousNodeError) -> Self {
        match error {
            TreeWalkerPreviousNodeError::InvalidState(error) => crate::Error::Dom(error),
            TreeWalkerPreviousNodeError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `TreeWalkerNextNode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum TreeWalkerNextNodeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<TreeWalkerNextNodeError> for crate::Error {
    fn from(error: TreeWalkerNextNodeError) -> Self {
        match error {
            TreeWalkerNextNodeError::InvalidState(error) => crate::Error::Dom(error),
            TreeWalkerNextNodeError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `DomTokenListAdd` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DomTokenListAddError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DomTokenListAddError> for crate::Error {
    fn from(error: DomTokenListAddError) -> Self {
        match error {
            DomTokenListAddError::Syntax(error) => crate::Error::Dom(error),
            DomTokenListAddError::InvalidCharacter(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DomTokenListRemove` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DomTokenListRemoveError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DomTokenListRemoveError> for crate::Error {
    fn from(error: DomTokenListRemoveError) -> Self {
        match error {
            DomTokenListRemoveError::Syntax(error) => crate::Error::Dom(error),
            DomTokenListRemoveError::InvalidCharacter(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DomTokenListToggle` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DomTokenListToggleError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DomTokenListToggleError> for crate::Error {
    fn from(error: DomTokenListToggleError) -> Self {
        match error {
            DomTokenListToggleError::Syntax(error) => crate::Error::Dom(error),
            DomTokenListToggleError::InvalidCharacter(error) => crate::Error::Dom(error),
        }
    }
}
