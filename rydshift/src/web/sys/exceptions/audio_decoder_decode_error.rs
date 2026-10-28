// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `AudioDecoderDecode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum AudioDecoderDecodeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<AudioDecoderDecodeError> for crate::web::Error {
    fn from(error: AudioDecoderDecodeError) -> Self {
        match error {
            AudioDecoderDecodeError::InvalidState(error) => crate::web::Error::Dom(error),
            AudioDecoderDecodeError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `VideoDecoderConfigure` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum VideoDecoderConfigureError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<VideoDecoderConfigureError> for crate::web::Error {
    fn from(error: VideoDecoderConfigureError) -> Self {
        match error {
            VideoDecoderConfigureError::Type(error) => crate::web::Error::Js(error),
            VideoDecoderConfigureError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `VideoDecoderDecode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum VideoDecoderDecodeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<VideoDecoderDecodeError> for crate::web::Error {
    fn from(error: VideoDecoderDecodeError) -> Self {
        match error {
            VideoDecoderDecodeError::InvalidState(error) => crate::web::Error::Dom(error),
            VideoDecoderDecodeError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `AudioEncoderConfigure` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum AudioEncoderConfigureError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<AudioEncoderConfigureError> for crate::web::Error {
    fn from(error: AudioEncoderConfigureError) -> Self {
        match error {
            AudioEncoderConfigureError::Type(error) => crate::web::Error::Js(error),
            AudioEncoderConfigureError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `AudioEncoderEncode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum AudioEncoderEncodeError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<AudioEncoderEncodeError> for crate::web::Error {
    fn from(error: AudioEncoderEncodeError) -> Self {
        match error {
            AudioEncoderEncodeError::Type(error) => crate::web::Error::Js(error),
            AudioEncoderEncodeError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `VideoEncoderConfigure` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum VideoEncoderConfigureError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<VideoEncoderConfigureError> for crate::web::Error {
    fn from(error: VideoEncoderConfigureError) -> Self {
        match error {
            VideoEncoderConfigureError::Type(error) => crate::web::Error::Js(error),
            VideoEncoderConfigureError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `VideoEncoderEncode` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum VideoEncoderEncodeError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<VideoEncoderEncodeError> for crate::web::Error {
    fn from(error: VideoEncoderEncodeError) -> Self {
        match error {
            VideoEncoderEncodeError::Type(error) => crate::web::Error::Js(error),
            VideoEncoderEncodeError::InvalidState(error) => crate::web::Error::Dom(error),
            VideoEncoderEncodeError::Data(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `AudioDataAllocationSize` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum AudioDataAllocationSizeError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<AudioDataAllocationSizeError> for crate::web::Error {
    fn from(error: AudioDataAllocationSizeError) -> Self {
        match error {
            AudioDataAllocationSizeError::InvalidState(error) => crate::web::Error::Dom(error),
            AudioDataAllocationSizeError::Range(error) => crate::web::Error::Js(error),
            AudioDataAllocationSizeError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `AudioDataCopyTo` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum AudioDataCopyToError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<AudioDataCopyToError> for crate::web::Error {
    fn from(error: AudioDataCopyToError) -> Self {
        match error {
            AudioDataCopyToError::InvalidState(error) => crate::web::Error::Dom(error),
            AudioDataCopyToError::Range(error) => crate::web::Error::Js(error),
            AudioDataCopyToError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `VideoFrameConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum VideoFrameConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataCloneError"))]
    DataClone(DomException),
}

impl From<VideoFrameConstructorError> for crate::web::Error {
    fn from(error: VideoFrameConstructorError) -> Self {
        match error {
            VideoFrameConstructorError::InvalidState(error) => crate::web::Error::Dom(error),
            VideoFrameConstructorError::Security(error) => crate::web::Error::Dom(error),
            VideoFrameConstructorError::Type(error) => crate::web::Error::Js(error),
            VideoFrameConstructorError::DataClone(error) => crate::web::Error::Dom(error),
        }
    }
}
