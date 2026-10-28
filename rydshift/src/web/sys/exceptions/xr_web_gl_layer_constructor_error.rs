// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `XrWebGlLayerConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum XrWebGlLayerConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<XrWebGlLayerConstructorError> for crate::web::Error {
    fn from(error: XrWebGlLayerConstructorError) -> Self {
        match error {
            XrWebGlLayerConstructorError::Type(error) => crate::web::Error::Js(error),
            XrWebGlLayerConstructorError::Range(error) => crate::web::Error::Js(error),
            XrWebGlLayerConstructorError::InvalidState(error) => crate::web::Error::Dom(error),
            XrWebGlLayerConstructorError::Operation(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `XrWebGlLayerGetViewport` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum XrWebGlLayerGetViewportError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<XrWebGlLayerGetViewportError> for crate::web::Error {
    fn from(error: XrWebGlLayerGetViewportError) -> Self {
        match error {
            XrWebGlLayerGetViewportError::InvalidState(error) => crate::web::Error::Dom(error),
            XrWebGlLayerGetViewportError::Type(error) => crate::web::Error::Js(error),
            XrWebGlLayerGetViewportError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `XrHitTestResultGetPose` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum XrHitTestResultGetPoseError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<XrHitTestResultGetPoseError> for crate::web::Error {
    fn from(error: XrHitTestResultGetPoseError) -> Self {
        match error {
            XrHitTestResultGetPoseError::InvalidState(error) => crate::web::Error::Dom(error),
            XrHitTestResultGetPoseError::Security(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `XrRayConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum XrRayConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<XrRayConstructorError> for crate::web::Error {
    fn from(error: XrRayConstructorError) -> Self {
        match error {
            XrRayConstructorError::Type(error) => crate::web::Error::Js(error),
            XrRayConstructorError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `XrWebGlBindingConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum XrWebGlBindingConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<XrWebGlBindingConstructorError> for crate::web::Error {
    fn from(error: XrWebGlBindingConstructorError) -> Self {
        match error {
            XrWebGlBindingConstructorError::Type(error) => crate::web::Error::Js(error),
            XrWebGlBindingConstructorError::Range(error) => crate::web::Error::Js(error),
            XrWebGlBindingConstructorError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `XrWebGlBindingCreateProjectionLayer` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum XrWebGlBindingCreateProjectionLayerError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<XrWebGlBindingCreateProjectionLayerError> for crate::web::Error {
    fn from(error: XrWebGlBindingCreateProjectionLayerError) -> Self {
        match error {
            XrWebGlBindingCreateProjectionLayerError::Type(error) => crate::web::Error::Js(error),
            XrWebGlBindingCreateProjectionLayerError::Range(error) => crate::web::Error::Js(error),
            XrWebGlBindingCreateProjectionLayerError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            XrWebGlBindingCreateProjectionLayerError::NotSupported(error) => {
                crate::web::Error::Dom(error)
            }
            XrWebGlBindingCreateProjectionLayerError::Operation(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `XrWebGlBindingCreateQuadLayer` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum XrWebGlBindingCreateQuadLayerError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<XrWebGlBindingCreateQuadLayerError> for crate::web::Error {
    fn from(error: XrWebGlBindingCreateQuadLayerError) -> Self {
        match error {
            XrWebGlBindingCreateQuadLayerError::NotSupported(error) => {
                crate::web::Error::Dom(error)
            }
            XrWebGlBindingCreateQuadLayerError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            XrWebGlBindingCreateQuadLayerError::Type(error) => crate::web::Error::Js(error),
            XrWebGlBindingCreateQuadLayerError::Range(error) => crate::web::Error::Js(error),
            XrWebGlBindingCreateQuadLayerError::Operation(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `XrWebGlBindingCreateCylinderLayer` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum XrWebGlBindingCreateCylinderLayerError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<XrWebGlBindingCreateCylinderLayerError> for crate::web::Error {
    fn from(error: XrWebGlBindingCreateCylinderLayerError) -> Self {
        match error {
            XrWebGlBindingCreateCylinderLayerError::NotSupported(error) => {
                crate::web::Error::Dom(error)
            }
            XrWebGlBindingCreateCylinderLayerError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            XrWebGlBindingCreateCylinderLayerError::Type(error) => crate::web::Error::Js(error),
            XrWebGlBindingCreateCylinderLayerError::Range(error) => crate::web::Error::Js(error),
            XrWebGlBindingCreateCylinderLayerError::Operation(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}
