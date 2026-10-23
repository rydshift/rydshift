// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `AudioDataCopyTo` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum AudioDataCopyToError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<AudioDataCopyToError> for crate::Error {
    fn from(error: AudioDataCopyToError) -> Self {
        match error {
            AudioDataCopyToError::InvalidState(error) => crate::Error::Dom(error),
            AudioDataCopyToError::Range(error) => crate::Error::Js(error),
            AudioDataCopyToError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `VideoFrameConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum VideoFrameConstructorError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataCloneError"))]
    DataClone(DomException),
}

impl From<VideoFrameConstructorError> for crate::Error {
    fn from(error: VideoFrameConstructorError) -> Self {
        match error {
            VideoFrameConstructorError::InvalidState(error) => crate::Error::Dom(error),
            VideoFrameConstructorError::Security(error) => crate::Error::Dom(error),
            VideoFrameConstructorError::Type(error) => crate::Error::Js(error),
            VideoFrameConstructorError::DataClone(error) => crate::Error::Dom(error),
        }
    }
}

/// What `VideoFrameAllocationSize` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum VideoFrameAllocationSizeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<VideoFrameAllocationSizeError> for crate::Error {
    fn from(error: VideoFrameAllocationSizeError) -> Self {
        match error {
            VideoFrameAllocationSizeError::InvalidState(error) => crate::Error::Dom(error),
            VideoFrameAllocationSizeError::NotSupported(error) => crate::Error::Dom(error),
            VideoFrameAllocationSizeError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `ImageDecoderConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ImageDecoderConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataCloneError"))]
    DataClone(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ImageDecoderConstructorError> for crate::Error {
    fn from(error: ImageDecoderConstructorError) -> Self {
        match error {
            ImageDecoderConstructorError::Type(error) => crate::Error::Js(error),
            ImageDecoderConstructorError::DataClone(error) => crate::Error::Dom(error),
            ImageDecoderConstructorError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `CryptoGetRandomValues` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CryptoGetRandomValuesError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TypeMismatchError"))]
    TypeMismatch(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "QuotaExceededError"))]
    QuotaExceededErrorException(DomException),
}

impl From<CryptoGetRandomValuesError> for crate::Error {
    fn from(error: CryptoGetRandomValuesError) -> Self {
        match error {
            CryptoGetRandomValuesError::TypeMismatch(error) => crate::Error::Dom(error),
            CryptoGetRandomValuesError::QuotaExceededErrorException(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `RtcPeerConnectionAddTrack` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RtcPeerConnectionAddTrackError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<RtcPeerConnectionAddTrackError> for crate::Error {
    fn from(error: RtcPeerConnectionAddTrackError) -> Self {
        match error {
            RtcPeerConnectionAddTrackError::InvalidState(error) => crate::Error::Dom(error),
            RtcPeerConnectionAddTrackError::InvalidAccess(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RtcPeerConnectionRemoveTrack` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RtcPeerConnectionRemoveTrackError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<RtcPeerConnectionRemoveTrackError> for crate::Error {
    fn from(error: RtcPeerConnectionRemoveTrackError) -> Self {
        match error {
            RtcPeerConnectionRemoveTrackError::InvalidState(error) => crate::Error::Dom(error),
            RtcPeerConnectionRemoveTrackError::InvalidAccess(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RtcPeerConnectionCreateDataChannel` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RtcPeerConnectionCreateDataChannelError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "OperationError"))]
    Operation(DomException),
}

impl From<RtcPeerConnectionCreateDataChannelError> for crate::Error {
    fn from(error: RtcPeerConnectionCreateDataChannelError) -> Self {
        match error {
            RtcPeerConnectionCreateDataChannelError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            RtcPeerConnectionCreateDataChannelError::Type(error) => crate::Error::Js(error),
            RtcPeerConnectionCreateDataChannelError::Operation(error) => crate::Error::Dom(error),
        }
    }
}

/// What `RtcRtpTransceiverSetDirection` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum RtcRtpTransceiverSetDirectionError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<RtcRtpTransceiverSetDirectionError> for crate::Error {
    fn from(error: RtcRtpTransceiverSetDirectionError) -> Self {
        match error {
            RtcRtpTransceiverSetDirectionError::InvalidState(error) => crate::Error::Dom(error),
            RtcRtpTransceiverSetDirectionError::Type(error) => crate::Error::Js(error),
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
