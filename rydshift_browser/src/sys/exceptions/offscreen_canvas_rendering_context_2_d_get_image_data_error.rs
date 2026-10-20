// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `OffscreenCanvasRenderingContext2DGetImageData` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum OffscreenCanvasRenderingContext2DGetImageDataError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<OffscreenCanvasRenderingContext2DGetImageDataError> for crate::Error {
    fn from(error: OffscreenCanvasRenderingContext2DGetImageDataError) -> Self {
        match error {
            OffscreenCanvasRenderingContext2DGetImageDataError::IndexSize(error) => {
                crate::Error::Dom(error)
            }
            OffscreenCanvasRenderingContext2DGetImageDataError::Security(error) => {
                crate::Error::Dom(error)
            }
            OffscreenCanvasRenderingContext2DGetImageDataError::Type(error) => {
                crate::Error::Js(error)
            }
            OffscreenCanvasRenderingContext2DGetImageDataError::Range(error) => {
                crate::Error::Js(error)
            }
            OffscreenCanvasRenderingContext2DGetImageDataError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `CustomElementRegistryDefine` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CustomElementRegistryDefineError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<CustomElementRegistryDefineError> for crate::Error {
    fn from(error: CustomElementRegistryDefineError) -> Self {
        match error {
            CustomElementRegistryDefineError::Type(error) => crate::Error::Js(error),
            CustomElementRegistryDefineError::Syntax(error) => crate::Error::Dom(error),
            CustomElementRegistryDefineError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ElementInternalsSetValidity` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ElementInternalsSetValidityError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<ElementInternalsSetValidityError> for crate::Error {
    fn from(error: ElementInternalsSetValidityError) -> Self {
        match error {
            ElementInternalsSetValidityError::NotSupported(error) => crate::Error::Dom(error),
            ElementInternalsSetValidityError::Type(error) => crate::Error::Js(error),
            ElementInternalsSetValidityError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `NavigateEventIntercept` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum NavigateEventInterceptError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<NavigateEventInterceptError> for crate::Error {
    fn from(error: NavigateEventInterceptError) -> Self {
        match error {
            NavigateEventInterceptError::InvalidState(error) => crate::Error::Dom(error),
            NavigateEventInterceptError::Security(error) => crate::Error::Dom(error),
        }
    }
}

/// What `NavigateEventScroll` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum NavigateEventScrollError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<NavigateEventScrollError> for crate::Error {
    fn from(error: NavigateEventScrollError) -> Self {
        match error {
            NavigateEventScrollError::InvalidState(error) => crate::Error::Dom(error),
            NavigateEventScrollError::Security(error) => crate::Error::Dom(error),
        }
    }
}

/// What `NavigationPrecommitControllerAddHandler` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum NavigationPrecommitControllerAddHandlerError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<NavigationPrecommitControllerAddHandlerError> for crate::Error {
    fn from(error: NavigationPrecommitControllerAddHandlerError) -> Self {
        match error {
            NavigationPrecommitControllerAddHandlerError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            NavigationPrecommitControllerAddHandlerError::Security(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `NavigatorRegisterProtocolHandler` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum NavigatorRegisterProtocolHandlerError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<NavigatorRegisterProtocolHandlerError> for crate::Error {
    fn from(error: NavigatorRegisterProtocolHandlerError) -> Self {
        match error {
            NavigatorRegisterProtocolHandlerError::Security(error) => crate::Error::Dom(error),
            NavigatorRegisterProtocolHandlerError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `NavigatorUnregisterProtocolHandler` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum NavigatorUnregisterProtocolHandlerError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<NavigatorUnregisterProtocolHandlerError> for crate::Error {
    fn from(error: NavigatorUnregisterProtocolHandlerError) -> Self {
        match error {
            NavigatorUnregisterProtocolHandlerError::Security(error) => crate::Error::Dom(error),
            NavigatorUnregisterProtocolHandlerError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ImageDataConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ImageDataConstructorError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<ImageDataConstructorError> for crate::Error {
    fn from(error: ImageDataConstructorError) -> Self {
        match error {
            ImageDataConstructorError::IndexSize(error) => crate::Error::Dom(error),
            ImageDataConstructorError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}
