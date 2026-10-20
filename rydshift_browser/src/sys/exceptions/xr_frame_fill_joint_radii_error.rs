// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `XrFrameFillJointRadii` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrFrameFillJointRadiiError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<XrFrameFillJointRadiiError> for crate::Error {
    fn from(error: XrFrameFillJointRadiiError) -> Self {
        match error {
            XrFrameFillJointRadiiError::InvalidState(error) => crate::Error::Dom(error),
            XrFrameFillJointRadiiError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `XrFrameFillPoses` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrFrameFillPosesError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<XrFrameFillPosesError> for crate::Error {
    fn from(error: XrFrameFillPosesError) -> Self {
        match error {
            XrFrameFillPosesError::InvalidState(error) => crate::Error::Dom(error),
            XrFrameFillPosesError::Type(error) => crate::Error::Js(error),
            XrFrameFillPosesError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `XrReferenceSpaceGetOffsetReferenceSpace` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrReferenceSpaceGetOffsetReferenceSpaceError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<XrReferenceSpaceGetOffsetReferenceSpaceError> for crate::Error {
    fn from(error: XrReferenceSpaceGetOffsetReferenceSpaceError) -> Self {
        match error {
            XrReferenceSpaceGetOffsetReferenceSpaceError::Type(error) => crate::Error::Js(error),
            XrReferenceSpaceGetOffsetReferenceSpaceError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `XrRigidTransformConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrRigidTransformConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<XrRigidTransformConstructorError> for crate::Error {
    fn from(error: XrRigidTransformConstructorError) -> Self {
        match error {
            XrRigidTransformConstructorError::Type(error) => crate::Error::Js(error),
            XrRigidTransformConstructorError::Range(error) => crate::Error::Js(error),
            XrRigidTransformConstructorError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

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

/// What `NodeCloneNode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum NodeCloneNodeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<NodeCloneNodeError> for crate::Error {
    fn from(error: NodeCloneNodeError) -> Self {
        match error {
            NodeCloneNodeError::NotSupported(error) => crate::Error::Dom(error),
            NodeCloneNodeError::HierarchyRequest(error) => crate::Error::Dom(error),
            NodeCloneNodeError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentCreateElement` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentCreateElementError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<DocumentCreateElementError> for crate::Error {
    fn from(error: DocumentCreateElementError) -> Self {
        match error {
            DocumentCreateElementError::InvalidCharacter(error) => crate::Error::Dom(error),
            DocumentCreateElementError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentCreateCdataSection` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentCreateCdataSectionError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidCharacterError"))]
    InvalidCharacter(DomException),
}

impl From<DocumentCreateCdataSectionError> for crate::Error {
    fn from(error: DocumentCreateCdataSectionError) -> Self {
        match error {
            DocumentCreateCdataSectionError::NotSupported(error) => crate::Error::Dom(error),
            DocumentCreateCdataSectionError::InvalidCharacter(error) => crate::Error::Dom(error),
        }
    }
}

/// What `DocumentImportNode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum DocumentImportNodeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<DocumentImportNodeError> for crate::Error {
    fn from(error: DocumentImportNodeError) -> Self {
        match error {
            DocumentImportNodeError::NotSupported(error) => crate::Error::Dom(error),
            DocumentImportNodeError::HierarchyRequest(error) => crate::Error::Dom(error),
            DocumentImportNodeError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}
