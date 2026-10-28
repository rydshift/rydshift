// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `CssNumericValueTo` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CssNumericValueToError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<CssNumericValueToError> for crate::web::Error {
    fn from(error: CssNumericValueToError) -> Self {
        match error {
            CssNumericValueToError::Syntax(error) => crate::web::Error::Dom(error),
            CssNumericValueToError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `CssNumericValueToSum` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CssNumericValueToSumError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<CssNumericValueToSumError> for crate::web::Error {
    fn from(error: CssNumericValueToSumError) -> Self {
        match error {
            CssNumericValueToSumError::Syntax(error) => crate::web::Error::Dom(error),
            CssNumericValueToSumError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `CssMathSumConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CssMathSumConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<CssMathSumConstructorError> for crate::web::Error {
    fn from(error: CssMathSumConstructorError) -> Self {
        match error {
            CssMathSumConstructorError::Syntax(error) => crate::web::Error::Dom(error),
            CssMathSumConstructorError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `CssStyleSheetInsertRule` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CssStyleSheetInsertRuleError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetInsertRuleError> for crate::web::Error {
    fn from(error: CssStyleSheetInsertRuleError) -> Self {
        match error {
            CssStyleSheetInsertRuleError::Security(error) => crate::web::Error::Dom(error),
            CssStyleSheetInsertRuleError::NotAllowed(error) => crate::web::Error::Dom(error),
            CssStyleSheetInsertRuleError::Syntax(error) => crate::web::Error::Dom(error),
            CssStyleSheetInsertRuleError::IndexSize(error) => crate::web::Error::Dom(error),
            CssStyleSheetInsertRuleError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            CssStyleSheetInsertRuleError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `CssStyleSheetDeleteRule` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CssStyleSheetDeleteRuleError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetDeleteRuleError> for crate::web::Error {
    fn from(error: CssStyleSheetDeleteRuleError) -> Self {
        match error {
            CssStyleSheetDeleteRuleError::Security(error) => crate::web::Error::Dom(error),
            CssStyleSheetDeleteRuleError::NotAllowed(error) => crate::web::Error::Dom(error),
            CssStyleSheetDeleteRuleError::IndexSize(error) => crate::web::Error::Dom(error),
            CssStyleSheetDeleteRuleError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `CssStyleSheetReplace` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CssStyleSheetReplaceError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetReplaceError> for crate::web::Error {
    fn from(error: CssStyleSheetReplaceError) -> Self {
        match error {
            CssStyleSheetReplaceError::NotAllowed(error) => crate::web::Error::Dom(error),
            CssStyleSheetReplaceError::IndexSize(error) => crate::web::Error::Dom(error),
            CssStyleSheetReplaceError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `CssStyleSheetAddRule` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CssStyleSheetAddRuleError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CssStyleSheetAddRuleError> for crate::web::Error {
    fn from(error: CssStyleSheetAddRuleError) -> Self {
        match error {
            CssStyleSheetAddRuleError::Security(error) => crate::web::Error::Dom(error),
            CssStyleSheetAddRuleError::NotAllowed(error) => crate::web::Error::Dom(error),
            CssStyleSheetAddRuleError::Syntax(error) => crate::web::Error::Dom(error),
            CssStyleSheetAddRuleError::IndexSize(error) => crate::web::Error::Dom(error),
            CssStyleSheetAddRuleError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            CssStyleSheetAddRuleError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `NodeCloneNode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum NodeCloneNodeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<NodeCloneNodeError> for crate::web::Error {
    fn from(error: NodeCloneNodeError) -> Self {
        match error {
            NodeCloneNodeError::NotSupported(error) => crate::web::Error::Dom(error),
            NodeCloneNodeError::HierarchyRequest(error) => crate::web::Error::Dom(error),
            NodeCloneNodeError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DocumentCreateElement` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DocumentCreateElementError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<DocumentCreateElementError> for crate::web::Error {
    fn from(error: DocumentCreateElementError) -> Self {
        match error {
            DocumentCreateElementError::InvalidCharacter(error) => crate::web::Error::Dom(error),
            DocumentCreateElementError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}
