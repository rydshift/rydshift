// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `WebSocketClose` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum WebSocketCloseError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<WebSocketCloseError> for crate::Error {
    fn from(error: WebSocketCloseError) -> Self {
        match error {
            WebSocketCloseError::InvalidAccess(error) => crate::Error::Dom(error),
            WebSocketCloseError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `WebTransportClose` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum WebTransportCloseError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<WebTransportCloseError> for crate::Error {
    fn from(error: WebTransportCloseError) -> Self {
        match error {
            WebTransportCloseError::Type(error) => crate::Error::Js(error),
            WebTransportCloseError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `XrSessionUpdateRenderState` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrSessionUpdateRenderStateError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<XrSessionUpdateRenderStateError> for crate::Error {
    fn from(error: XrSessionUpdateRenderStateError) -> Self {
        match error {
            XrSessionUpdateRenderStateError::InvalidState(error) => crate::Error::Dom(error),
            XrSessionUpdateRenderStateError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrFrameGetViewerPose` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrFrameGetViewerPoseError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<XrFrameGetViewerPoseError> for crate::Error {
    fn from(error: XrFrameGetViewerPoseError) -> Self {
        match error {
            XrFrameGetViewerPoseError::InvalidState(error) => crate::Error::Dom(error),
            XrFrameGetViewerPoseError::Type(error) => crate::Error::Js(error),
            XrFrameGetViewerPoseError::Range(error) => crate::Error::Js(error),
            XrFrameGetViewerPoseError::Security(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrFrameGetPose` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrFrameGetPoseError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<XrFrameGetPoseError> for crate::Error {
    fn from(error: XrFrameGetPoseError) -> Self {
        match error {
            XrFrameGetPoseError::Type(error) => crate::Error::Js(error),
            XrFrameGetPoseError::Range(error) => crate::Error::Js(error),
            XrFrameGetPoseError::InvalidState(error) => crate::Error::Dom(error),
            XrFrameGetPoseError::Security(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrFrameGetJointPose` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrFrameGetJointPoseError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<XrFrameGetJointPoseError> for crate::Error {
    fn from(error: XrFrameGetJointPoseError) -> Self {
        match error {
            XrFrameGetJointPoseError::InvalidState(error) => crate::Error::Dom(error),
            XrFrameGetJointPoseError::Type(error) => crate::Error::Js(error),
            XrFrameGetJointPoseError::Range(error) => crate::Error::Js(error),
        }
    }
}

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
