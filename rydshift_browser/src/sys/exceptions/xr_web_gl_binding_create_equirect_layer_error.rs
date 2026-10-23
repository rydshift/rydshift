// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `XrWebGlBindingCreateEquirectLayer` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlBindingCreateEquirectLayerError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<XrWebGlBindingCreateEquirectLayerError> for crate::Error {
    fn from(error: XrWebGlBindingCreateEquirectLayerError) -> Self {
        match error {
            XrWebGlBindingCreateEquirectLayerError::NotSupported(error) => crate::Error::Dom(error),
            XrWebGlBindingCreateEquirectLayerError::InvalidState(error) => crate::Error::Dom(error),
            XrWebGlBindingCreateEquirectLayerError::Type(error) => crate::Error::Js(error),
            XrWebGlBindingCreateEquirectLayerError::Range(error) => crate::Error::Js(error),
            XrWebGlBindingCreateEquirectLayerError::Operation(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrWebGlBindingCreateCubeLayer` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlBindingCreateCubeLayerError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<XrWebGlBindingCreateCubeLayerError> for crate::Error {
    fn from(error: XrWebGlBindingCreateCubeLayerError) -> Self {
        match error {
            XrWebGlBindingCreateCubeLayerError::NotSupported(error) => crate::Error::Dom(error),
            XrWebGlBindingCreateCubeLayerError::InvalidState(error) => crate::Error::Dom(error),
            XrWebGlBindingCreateCubeLayerError::Type(error) => crate::Error::Js(error),
            XrWebGlBindingCreateCubeLayerError::Range(error) => crate::Error::Js(error),
            XrWebGlBindingCreateCubeLayerError::Operation(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrWebGlBindingGetSubImage` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlBindingGetSubImageError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<XrWebGlBindingGetSubImageError> for crate::Error {
    fn from(error: XrWebGlBindingGetSubImageError) -> Self {
        match error {
            XrWebGlBindingGetSubImageError::Type(error) => crate::Error::Js(error),
            XrWebGlBindingGetSubImageError::Range(error) => crate::Error::Js(error),
            XrWebGlBindingGetSubImageError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrWebGlBindingGetViewSubImage` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlBindingGetViewSubImageError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<XrWebGlBindingGetViewSubImageError> for crate::Error {
    fn from(error: XrWebGlBindingGetViewSubImageError) -> Self {
        match error {
            XrWebGlBindingGetViewSubImageError::Type(error) => crate::Error::Js(error),
            XrWebGlBindingGetViewSubImageError::Range(error) => crate::Error::Js(error),
            XrWebGlBindingGetViewSubImageError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XmlHttpRequestConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XmlHttpRequestConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<XmlHttpRequestConstructorError> for crate::Error {
    fn from(error: XmlHttpRequestConstructorError) -> Self {
        match error {
            XmlHttpRequestConstructorError::Type(error) => crate::Error::Js(error),
            XmlHttpRequestConstructorError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `XmlHttpRequestOpen` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XmlHttpRequestOpenError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<XmlHttpRequestOpenError> for crate::Error {
    fn from(error: XmlHttpRequestOpenError) -> Self {
        match error {
            XmlHttpRequestOpenError::InvalidState(error) => crate::Error::Dom(error),
            XmlHttpRequestOpenError::Syntax(error) => crate::Error::Dom(error),
            XmlHttpRequestOpenError::Security(error) => crate::Error::Dom(error),
            XmlHttpRequestOpenError::InvalidAccess(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XmlHttpRequestSetRequestHeader` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XmlHttpRequestSetRequestHeaderError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<XmlHttpRequestSetRequestHeaderError> for crate::Error {
    fn from(error: XmlHttpRequestSetRequestHeaderError) -> Self {
        match error {
            XmlHttpRequestSetRequestHeaderError::InvalidState(error) => crate::Error::Dom(error),
            XmlHttpRequestSetRequestHeaderError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XmlHttpRequestSetResponseType` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XmlHttpRequestSetResponseTypeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<XmlHttpRequestSetResponseTypeError> for crate::Error {
    fn from(error: XmlHttpRequestSetResponseTypeError) -> Self {
        match error {
            XmlHttpRequestSetResponseTypeError::InvalidState(error) => crate::Error::Dom(error),
            XmlHttpRequestSetResponseTypeError::InvalidAccess(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XmlHttpRequestResponse` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XmlHttpRequestResponseError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<XmlHttpRequestResponseError> for crate::Error {
    fn from(error: XmlHttpRequestResponseError) -> Self {
        match error {
            XmlHttpRequestResponseError::Type(error) => crate::Error::Js(error),
            XmlHttpRequestResponseError::Range(error) => crate::Error::Js(error),
        }
    }
}
