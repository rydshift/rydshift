// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `UsbInterfaceConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum UsbInterfaceConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<UsbInterfaceConstructorError> for crate::Error {
    fn from(error: UsbInterfaceConstructorError) -> Self {
        match error {
            UsbInterfaceConstructorError::Type(error) => crate::Error::Js(error),
            UsbInterfaceConstructorError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `UsbAlternateInterfaceConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum UsbAlternateInterfaceConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<UsbAlternateInterfaceConstructorError> for crate::Error {
    fn from(error: UsbAlternateInterfaceConstructorError) -> Self {
        match error {
            UsbAlternateInterfaceConstructorError::Type(error) => crate::Error::Js(error),
            UsbAlternateInterfaceConstructorError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `AudioDecoderConfigure` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum AudioDecoderConfigureError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<AudioDecoderConfigureError> for crate::Error {
    fn from(error: AudioDecoderConfigureError) -> Self {
        match error {
            AudioDecoderConfigureError::Type(error) => crate::Error::Js(error),
            AudioDecoderConfigureError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `AudioDecoderDecode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum AudioDecoderDecodeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<AudioDecoderDecodeError> for crate::Error {
    fn from(error: AudioDecoderDecodeError) -> Self {
        match error {
            AudioDecoderDecodeError::InvalidState(error) => crate::Error::Dom(error),
            AudioDecoderDecodeError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `VideoDecoderConfigure` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum VideoDecoderConfigureError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<VideoDecoderConfigureError> for crate::Error {
    fn from(error: VideoDecoderConfigureError) -> Self {
        match error {
            VideoDecoderConfigureError::Type(error) => crate::Error::Js(error),
            VideoDecoderConfigureError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `VideoDecoderDecode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum VideoDecoderDecodeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<VideoDecoderDecodeError> for crate::Error {
    fn from(error: VideoDecoderDecodeError) -> Self {
        match error {
            VideoDecoderDecodeError::InvalidState(error) => crate::Error::Dom(error),
            VideoDecoderDecodeError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `AudioEncoderConfigure` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum AudioEncoderConfigureError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<AudioEncoderConfigureError> for crate::Error {
    fn from(error: AudioEncoderConfigureError) -> Self {
        match error {
            AudioEncoderConfigureError::Type(error) => crate::Error::Js(error),
            AudioEncoderConfigureError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `AudioEncoderEncode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum AudioEncoderEncodeError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<AudioEncoderEncodeError> for crate::Error {
    fn from(error: AudioEncoderEncodeError) -> Self {
        match error {
            AudioEncoderEncodeError::Type(error) => crate::Error::Js(error),
            AudioEncoderEncodeError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `VideoEncoderConfigure` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum VideoEncoderConfigureError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<VideoEncoderConfigureError> for crate::Error {
    fn from(error: VideoEncoderConfigureError) -> Self {
        match error {
            VideoEncoderConfigureError::Type(error) => crate::Error::Js(error),
            VideoEncoderConfigureError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `VideoEncoderEncode` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum VideoEncoderEncodeError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "DataError"))]
    Data(DomException),
}

impl From<VideoEncoderEncodeError> for crate::Error {
    fn from(error: VideoEncoderEncodeError) -> Self {
        match error {
            VideoEncoderEncodeError::Type(error) => crate::Error::Js(error),
            VideoEncoderEncodeError::InvalidState(error) => crate::Error::Dom(error),
            VideoEncoderEncodeError::Data(error) => crate::Error::Dom(error),
        }
    }
}

/// What `AudioDataAllocationSize` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum AudioDataAllocationSizeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<AudioDataAllocationSizeError> for crate::Error {
    fn from(error: AudioDataAllocationSizeError) -> Self {
        match error {
            AudioDataAllocationSizeError::InvalidState(error) => crate::Error::Dom(error),
            AudioDataAllocationSizeError::Range(error) => crate::Error::Js(error),
            AudioDataAllocationSizeError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}
