// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `ElementInternalsSetValidity` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ElementInternalsSetValidityError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementInternalsSetValidityError> for crate::web::Error {
    fn from(error: ElementInternalsSetValidityError) -> Self {
        match error {
            ElementInternalsSetValidityError::NotSupported(error) => crate::web::Error::Dom(error),
            ElementInternalsSetValidityError::Type(error) => crate::web::Error::Js(error),
            ElementInternalsSetValidityError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `NavigateEventIntercept` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum NavigateEventInterceptError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<NavigateEventInterceptError> for crate::web::Error {
    fn from(error: NavigateEventInterceptError) -> Self {
        match error {
            NavigateEventInterceptError::InvalidState(error) => crate::web::Error::Dom(error),
            NavigateEventInterceptError::Security(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `NavigateEventScroll` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum NavigateEventScrollError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<NavigateEventScrollError> for crate::web::Error {
    fn from(error: NavigateEventScrollError) -> Self {
        match error {
            NavigateEventScrollError::InvalidState(error) => crate::web::Error::Dom(error),
            NavigateEventScrollError::Security(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `NavigationPrecommitControllerAddHandler` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum NavigationPrecommitControllerAddHandlerError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<NavigationPrecommitControllerAddHandlerError> for crate::web::Error {
    fn from(error: NavigationPrecommitControllerAddHandlerError) -> Self {
        match error {
            NavigationPrecommitControllerAddHandlerError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            NavigationPrecommitControllerAddHandlerError::Security(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `NavigatorRegisterProtocolHandler` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum NavigatorRegisterProtocolHandlerError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<NavigatorRegisterProtocolHandlerError> for crate::web::Error {
    fn from(error: NavigatorRegisterProtocolHandlerError) -> Self {
        match error {
            NavigatorRegisterProtocolHandlerError::Security(error) => crate::web::Error::Dom(error),
            NavigatorRegisterProtocolHandlerError::Syntax(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `NavigatorUnregisterProtocolHandler` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum NavigatorUnregisterProtocolHandlerError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<NavigatorUnregisterProtocolHandlerError> for crate::web::Error {
    fn from(error: NavigatorUnregisterProtocolHandlerError) -> Self {
        match error {
            NavigatorUnregisterProtocolHandlerError::Security(error) => {
                crate::web::Error::Dom(error)
            }
            NavigatorUnregisterProtocolHandlerError::Syntax(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ImageDataConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ImageDataConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<ImageDataConstructorError> for crate::web::Error {
    fn from(error: ImageDataConstructorError) -> Self {
        match error {
            ImageDataConstructorError::IndexSize(error) => crate::web::Error::Dom(error),
            ImageDataConstructorError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `SourceBufferSetMode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SourceBufferSetModeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferSetModeError> for crate::web::Error {
    fn from(error: SourceBufferSetModeError) -> Self {
        match error {
            SourceBufferSetModeError::InvalidState(error) => crate::web::Error::Dom(error),
            SourceBufferSetModeError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `SourceBufferSetTimestampOffset` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SourceBufferSetTimestampOffsetError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferSetTimestampOffsetError> for crate::web::Error {
    fn from(error: SourceBufferSetTimestampOffsetError) -> Self {
        match error {
            SourceBufferSetTimestampOffsetError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            SourceBufferSetTimestampOffsetError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `SourceBufferSetAppendWindowStart` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SourceBufferSetAppendWindowStartError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<SourceBufferSetAppendWindowStartError> for crate::web::Error {
    fn from(error: SourceBufferSetAppendWindowStartError) -> Self {
        match error {
            SourceBufferSetAppendWindowStartError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            SourceBufferSetAppendWindowStartError::Type(error) => crate::web::Error::Js(error),
        }
    }
}
