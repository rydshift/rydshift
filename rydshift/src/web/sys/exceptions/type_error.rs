// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// A `TypeError`.
#[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
pub struct TypeError(pub JsError);

impl From<TypeError> for crate::web::Error {
    fn from(error: TypeError) -> Self {
        crate::web::Error::Js(error.0)
    }
}

/// A `RangeError`.
#[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
pub struct RangeError(pub JsError);

impl From<RangeError> for crate::web::Error {
    fn from(error: RangeError) -> Self {
        crate::web::Error::Js(error.0)
    }
}

/// A `DOMException` named `InvalidStateError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
pub struct InvalidStateError(pub DomException);

impl From<InvalidStateError> for crate::web::Error {
    fn from(error: InvalidStateError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `SecurityError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
pub struct SecurityError(pub DomException);

impl From<SecurityError> for crate::web::Error {
    fn from(error: SecurityError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `DataError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
pub struct DataError(pub DomException);

impl From<DataError> for crate::web::Error {
    fn from(error: DataError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `NotFoundError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
pub struct NotFoundError(pub DomException);

impl From<NotFoundError> for crate::web::Error {
    fn from(error: NotFoundError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `InvalidAccessError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidAccessError"))]
pub struct InvalidAccessError(pub DomException);

impl From<InvalidAccessError> for crate::web::Error {
    fn from(error: InvalidAccessError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `TransactionInactiveError`.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(dom_exception = "TransactionInactiveError")
)]
pub struct TransactionInactiveError(pub DomException);

impl From<TransactionInactiveError> for crate::web::Error {
    fn from(error: TransactionInactiveError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `SyntaxError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
pub struct SyntaxError(pub DomException);

impl From<SyntaxError> for crate::web::Error {
    fn from(error: SyntaxError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `ConstraintError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "ConstraintError"))]
pub struct ConstraintError(pub DomException);

impl From<ConstraintError> for crate::web::Error {
    fn from(error: ConstraintError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `ReadOnlyError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "ReadOnlyError"))]
pub struct ReadOnlyError(pub DomException);

impl From<ReadOnlyError> for crate::web::Error {
    fn from(error: ReadOnlyError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `NotSupportedError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
pub struct NotSupportedError(pub DomException);

impl From<NotSupportedError> for crate::web::Error {
    fn from(error: NotSupportedError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `NotAllowedError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotAllowedError"))]
pub struct NotAllowedError(pub DomException);

impl From<NotAllowedError> for crate::web::Error {
    fn from(error: NotAllowedError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `InvalidModificationError`.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(dom_exception = "InvalidModificationError")
)]
pub struct InvalidModificationError(pub DomException);

impl From<InvalidModificationError> for crate::web::Error {
    fn from(error: InvalidModificationError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `IndexSizeError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
pub struct IndexSizeError(pub DomException);

impl From<IndexSizeError> for crate::web::Error {
    fn from(error: IndexSizeError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `HierarchyRequestError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
pub struct HierarchyRequestError(pub DomException);

impl From<HierarchyRequestError> for crate::web::Error {
    fn from(error: HierarchyRequestError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `NoModificationAllowedError`.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(dom_exception = "NoModificationAllowedError")
)]
pub struct NoModificationAllowedError(pub DomException);

impl From<NoModificationAllowedError> for crate::web::Error {
    fn from(error: NoModificationAllowedError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `InvalidCharacterError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
pub struct InvalidCharacterError(pub DomException);

impl From<InvalidCharacterError> for crate::web::Error {
    fn from(error: InvalidCharacterError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `NamespaceError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NamespaceError"))]
pub struct NamespaceError(pub DomException);

impl From<NamespaceError> for crate::web::Error {
    fn from(error: NamespaceError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}

/// A `DOMException` named `InvalidNodeTypeError`.
#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
pub struct InvalidNodeTypeError(pub DomException);

impl From<InvalidNodeTypeError> for crate::web::Error {
    fn from(error: InvalidNodeTypeError) -> Self {
        crate::web::Error::Dom(error.0)
    }
}
