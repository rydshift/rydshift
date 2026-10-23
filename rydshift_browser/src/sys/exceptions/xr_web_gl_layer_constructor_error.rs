// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `XrWebGlLayerConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlLayerConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<XrWebGlLayerConstructorError> for crate::Error {
    fn from(error: XrWebGlLayerConstructorError) -> Self {
        match error {
            XrWebGlLayerConstructorError::Type(error) => crate::Error::Js(error),
            XrWebGlLayerConstructorError::Range(error) => crate::Error::Js(error),
            XrWebGlLayerConstructorError::InvalidState(error) => crate::Error::Dom(error),
            XrWebGlLayerConstructorError::Operation(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrWebGlLayerGetViewport` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlLayerGetViewportError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<XrWebGlLayerGetViewportError> for crate::Error {
    fn from(error: XrWebGlLayerGetViewportError) -> Self {
        match error {
            XrWebGlLayerGetViewportError::InvalidState(error) => crate::Error::Dom(error),
            XrWebGlLayerGetViewportError::Type(error) => crate::Error::Js(error),
            XrWebGlLayerGetViewportError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `XrHitTestResultGetPose` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrHitTestResultGetPoseError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<XrHitTestResultGetPoseError> for crate::Error {
    fn from(error: XrHitTestResultGetPoseError) -> Self {
        match error {
            XrHitTestResultGetPoseError::InvalidState(error) => crate::Error::Dom(error),
            XrHitTestResultGetPoseError::Security(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrRayConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrRayConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<XrRayConstructorError> for crate::Error {
    fn from(error: XrRayConstructorError) -> Self {
        match error {
            XrRayConstructorError::Type(error) => crate::Error::Js(error),
            XrRayConstructorError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrWebGlBindingConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlBindingConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<XrWebGlBindingConstructorError> for crate::Error {
    fn from(error: XrWebGlBindingConstructorError) -> Self {
        match error {
            XrWebGlBindingConstructorError::Type(error) => crate::Error::Js(error),
            XrWebGlBindingConstructorError::Range(error) => crate::Error::Js(error),
            XrWebGlBindingConstructorError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrWebGlBindingCreateProjectionLayer` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlBindingCreateProjectionLayerError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<XrWebGlBindingCreateProjectionLayerError> for crate::Error {
    fn from(error: XrWebGlBindingCreateProjectionLayerError) -> Self {
        match error {
            XrWebGlBindingCreateProjectionLayerError::Type(error) => crate::Error::Js(error),
            XrWebGlBindingCreateProjectionLayerError::Range(error) => crate::Error::Js(error),
            XrWebGlBindingCreateProjectionLayerError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            XrWebGlBindingCreateProjectionLayerError::NotSupported(error) => {
                crate::Error::Dom(error)
            }
            XrWebGlBindingCreateProjectionLayerError::Operation(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrWebGlBindingCreateQuadLayer` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlBindingCreateQuadLayerError {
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

impl From<XrWebGlBindingCreateQuadLayerError> for crate::Error {
    fn from(error: XrWebGlBindingCreateQuadLayerError) -> Self {
        match error {
            XrWebGlBindingCreateQuadLayerError::NotSupported(error) => crate::Error::Dom(error),
            XrWebGlBindingCreateQuadLayerError::InvalidState(error) => crate::Error::Dom(error),
            XrWebGlBindingCreateQuadLayerError::Type(error) => crate::Error::Js(error),
            XrWebGlBindingCreateQuadLayerError::Range(error) => crate::Error::Js(error),
            XrWebGlBindingCreateQuadLayerError::Operation(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrWebGlBindingCreateCylinderLayer` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlBindingCreateCylinderLayerError {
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

impl From<XrWebGlBindingCreateCylinderLayerError> for crate::Error {
    fn from(error: XrWebGlBindingCreateCylinderLayerError) -> Self {
        match error {
            XrWebGlBindingCreateCylinderLayerError::NotSupported(error) => crate::Error::Dom(error),
            XrWebGlBindingCreateCylinderLayerError::InvalidState(error) => crate::Error::Dom(error),
            XrWebGlBindingCreateCylinderLayerError::Type(error) => crate::Error::Js(error),
            XrWebGlBindingCreateCylinderLayerError::Range(error) => crate::Error::Js(error),
            XrWebGlBindingCreateCylinderLayerError::Operation(error) => crate::Error::Dom(error),
        }
    }
}
