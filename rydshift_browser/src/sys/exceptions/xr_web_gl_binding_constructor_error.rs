// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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
