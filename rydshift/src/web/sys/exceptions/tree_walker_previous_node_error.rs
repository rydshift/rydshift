// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `TreeWalkerPreviousNode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum TreeWalkerPreviousNodeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<TreeWalkerPreviousNodeError> for crate::web::Error {
    fn from(error: TreeWalkerPreviousNodeError) -> Self {
        match error {
            TreeWalkerPreviousNodeError::InvalidState(error) => crate::web::Error::Dom(error),
            TreeWalkerPreviousNodeError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `TreeWalkerNextNode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum TreeWalkerNextNodeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<TreeWalkerNextNodeError> for crate::web::Error {
    fn from(error: TreeWalkerNextNodeError) -> Self {
        match error {
            TreeWalkerNextNodeError::InvalidState(error) => crate::web::Error::Dom(error),
            TreeWalkerNextNodeError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `DomTokenListAdd` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DomTokenListAddError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DomTokenListAddError> for crate::web::Error {
    fn from(error: DomTokenListAddError) -> Self {
        match error {
            DomTokenListAddError::Syntax(error) => crate::web::Error::Dom(error),
            DomTokenListAddError::InvalidCharacter(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DomTokenListRemove` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DomTokenListRemoveError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DomTokenListRemoveError> for crate::web::Error {
    fn from(error: DomTokenListRemoveError) -> Self {
        match error {
            DomTokenListRemoveError::Syntax(error) => crate::web::Error::Dom(error),
            DomTokenListRemoveError::InvalidCharacter(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DomTokenListToggle` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DomTokenListToggleError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DomTokenListToggleError> for crate::web::Error {
    fn from(error: DomTokenListToggleError) -> Self {
        match error {
            DomTokenListToggleError::Syntax(error) => crate::web::Error::Dom(error),
            DomTokenListToggleError::InvalidCharacter(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `DomTokenListReplace` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum DomTokenListReplaceError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DomTokenListReplaceError> for crate::web::Error {
    fn from(error: DomTokenListReplaceError) -> Self {
        match error {
            DomTokenListReplaceError::Syntax(error) => crate::web::Error::Dom(error),
            DomTokenListReplaceError::InvalidCharacter(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `FenceSetReportEventDataForAutomaticBeacons` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum FenceSetReportEventDataForAutomaticBeaconsError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<FenceSetReportEventDataForAutomaticBeaconsError> for crate::web::Error {
    fn from(error: FenceSetReportEventDataForAutomaticBeaconsError) -> Self {
        match error {
            FenceSetReportEventDataForAutomaticBeaconsError::Security(error) => {
                crate::web::Error::Dom(error)
            }
            FenceSetReportEventDataForAutomaticBeaconsError::Type(error) => {
                crate::web::Error::Js(error)
            }
        }
    }
}

/// What `FenceGetNestedConfigs` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum FenceGetNestedConfigsError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<FenceGetNestedConfigsError> for crate::web::Error {
    fn from(error: FenceGetNestedConfigsError) -> Self {
        match error {
            FenceGetNestedConfigsError::Type(error) => crate::web::Error::Js(error),
            FenceGetNestedConfigsError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ResponseConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ResponseConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ResponseConstructorError> for crate::web::Error {
    fn from(error: ResponseConstructorError) -> Self {
        match error {
            ResponseConstructorError::Type(error) => crate::web::Error::Js(error),
            ResponseConstructorError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ResponseRedirect` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ResponseRedirectError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ResponseRedirectError> for crate::web::Error {
    fn from(error: ResponseRedirectError) -> Self {
        match error {
            ResponseRedirectError::Type(error) => crate::web::Error::Js(error),
            ResponseRedirectError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ResponseJson` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ResponseJsonError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ResponseJsonError> for crate::web::Error {
    fn from(error: ResponseJsonError) -> Self {
        match error {
            ResponseJsonError::Type(error) => crate::web::Error::Js(error),
            ResponseJsonError::Range(error) => crate::web::Error::Js(error),
        }
    }
}
