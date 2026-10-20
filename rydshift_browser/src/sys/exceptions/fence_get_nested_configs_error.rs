// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `FenceGetNestedConfigs` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FenceGetNestedConfigsError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<FenceGetNestedConfigsError> for crate::Error {
    fn from(error: FenceGetNestedConfigsError) -> Self {
        match error {
            FenceGetNestedConfigsError::Type(error) => crate::Error::Js(error),
            FenceGetNestedConfigsError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `RtcRtpScriptTransformerGenerateKeyFrame` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RtcRtpScriptTransformerGenerateKeyFrameError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<RtcRtpScriptTransformerGenerateKeyFrameError> for crate::Error {
    fn from(error: RtcRtpScriptTransformerGenerateKeyFrameError) -> Self {
        match error {
            RtcRtpScriptTransformerGenerateKeyFrameError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            RtcRtpScriptTransformerGenerateKeyFrameError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `FileReaderSyncReadAsArrayBuffer` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FileReaderSyncReadAsArrayBufferError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<FileReaderSyncReadAsArrayBufferError> for crate::Error {
    fn from(error: FileReaderSyncReadAsArrayBufferError) -> Self {
        match error {
            FileReaderSyncReadAsArrayBufferError::Type(error) => crate::Error::Js(error),
            FileReaderSyncReadAsArrayBufferError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `FileReaderSyncReadAsBinaryString` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FileReaderSyncReadAsBinaryStringError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<FileReaderSyncReadAsBinaryStringError> for crate::Error {
    fn from(error: FileReaderSyncReadAsBinaryStringError) -> Self {
        match error {
            FileReaderSyncReadAsBinaryStringError::Type(error) => crate::Error::Js(error),
            FileReaderSyncReadAsBinaryStringError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `FileReaderSyncReadAsText` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FileReaderSyncReadAsTextError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<FileReaderSyncReadAsTextError> for crate::Error {
    fn from(error: FileReaderSyncReadAsTextError) -> Self {
        match error {
            FileReaderSyncReadAsTextError::Type(error) => crate::Error::Js(error),
            FileReaderSyncReadAsTextError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `FileReaderSyncReadAsDataUrl` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FileReaderSyncReadAsDataUrlError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<FileReaderSyncReadAsDataUrlError> for crate::Error {
    fn from(error: FileReaderSyncReadAsDataUrlError) -> Self {
        match error {
            FileReaderSyncReadAsDataUrlError::Type(error) => crate::Error::Js(error),
            FileReaderSyncReadAsDataUrlError::Range(error) => crate::Error::Js(error),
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
