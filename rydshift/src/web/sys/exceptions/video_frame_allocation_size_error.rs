// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `VideoFrameAllocationSize` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum VideoFrameAllocationSizeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<VideoFrameAllocationSizeError> for crate::web::Error {
    fn from(error: VideoFrameAllocationSizeError) -> Self {
        match error {
            VideoFrameAllocationSizeError::InvalidState(error) => crate::web::Error::Dom(error),
            VideoFrameAllocationSizeError::NotSupported(error) => crate::web::Error::Dom(error),
            VideoFrameAllocationSizeError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ImageDecoderConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ImageDecoderConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataCloneError"))]
    DataClone(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ImageDecoderConstructorError> for crate::web::Error {
    fn from(error: ImageDecoderConstructorError) -> Self {
        match error {
            ImageDecoderConstructorError::Type(error) => crate::web::Error::Js(error),
            ImageDecoderConstructorError::DataClone(error) => crate::web::Error::Dom(error),
            ImageDecoderConstructorError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `CryptoGetRandomValues` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CryptoGetRandomValuesError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "TypeMismatchError"))]
    TypeMismatch(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "QuotaExceededError"))]
    QuotaExceededErrorException(DomException),
}

impl From<CryptoGetRandomValuesError> for crate::web::Error {
    fn from(error: CryptoGetRandomValuesError) -> Self {
        match error {
            CryptoGetRandomValuesError::TypeMismatch(error) => crate::web::Error::Dom(error),
            CryptoGetRandomValuesError::QuotaExceededErrorException(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `RtcPeerConnectionAddTrack` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RtcPeerConnectionAddTrackError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<RtcPeerConnectionAddTrackError> for crate::web::Error {
    fn from(error: RtcPeerConnectionAddTrackError) -> Self {
        match error {
            RtcPeerConnectionAddTrackError::InvalidState(error) => crate::web::Error::Dom(error),
            RtcPeerConnectionAddTrackError::InvalidAccess(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `RtcPeerConnectionRemoveTrack` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RtcPeerConnectionRemoveTrackError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<RtcPeerConnectionRemoveTrackError> for crate::web::Error {
    fn from(error: RtcPeerConnectionRemoveTrackError) -> Self {
        match error {
            RtcPeerConnectionRemoveTrackError::InvalidState(error) => crate::web::Error::Dom(error),
            RtcPeerConnectionRemoveTrackError::InvalidAccess(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `RtcPeerConnectionCreateDataChannel` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RtcPeerConnectionCreateDataChannelError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<RtcPeerConnectionCreateDataChannelError> for crate::web::Error {
    fn from(error: RtcPeerConnectionCreateDataChannelError) -> Self {
        match error {
            RtcPeerConnectionCreateDataChannelError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            RtcPeerConnectionCreateDataChannelError::Type(error) => crate::web::Error::Js(error),
            RtcPeerConnectionCreateDataChannelError::Operation(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `RtcRtpTransceiverSetDirection` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RtcRtpTransceiverSetDirectionError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<RtcRtpTransceiverSetDirectionError> for crate::web::Error {
    fn from(error: RtcRtpTransceiverSetDirectionError) -> Self {
        match error {
            RtcRtpTransceiverSetDirectionError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            RtcRtpTransceiverSetDirectionError::Type(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `RtcRtpScriptTransformerGenerateKeyFrame` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum RtcRtpScriptTransformerGenerateKeyFrameError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
}

impl From<RtcRtpScriptTransformerGenerateKeyFrameError> for crate::web::Error {
    fn from(error: RtcRtpScriptTransformerGenerateKeyFrameError) -> Self {
        match error {
            RtcRtpScriptTransformerGenerateKeyFrameError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            RtcRtpScriptTransformerGenerateKeyFrameError::Type(error) => {
                crate::web::Error::Js(error)
            }
        }
    }
}

/// What `WebSocketClose` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum WebSocketCloseError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<WebSocketCloseError> for crate::web::Error {
    fn from(error: WebSocketCloseError) -> Self {
        match error {
            WebSocketCloseError::InvalidAccess(error) => crate::web::Error::Dom(error),
            WebSocketCloseError::Syntax(error) => crate::web::Error::Dom(error),
        }
    }
}
