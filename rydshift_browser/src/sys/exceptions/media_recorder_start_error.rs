// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `MediaRecorderStart` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum MediaRecorderStartError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<MediaRecorderStartError> for crate::Error {
    fn from(error: MediaRecorderStartError) -> Self {
        match error {
            MediaRecorderStartError::InvalidState(error) => crate::Error::Dom(error),
            MediaRecorderStartError::Security(error) => crate::Error::Dom(error),
            MediaRecorderStartError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `StorageAccessHandleSessionStorage` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum StorageAccessHandleSessionStorageError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<StorageAccessHandleSessionStorageError> for crate::Error {
    fn from(error: StorageAccessHandleSessionStorageError) -> Self {
        match error {
            StorageAccessHandleSessionStorageError::InvalidState(error) => crate::Error::Dom(error),
            StorageAccessHandleSessionStorageError::Security(error) => crate::Error::Dom(error),
        }
    }
}

/// What `StorageAccessHandleLocalStorage` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum StorageAccessHandleLocalStorageError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<StorageAccessHandleLocalStorageError> for crate::Error {
    fn from(error: StorageAccessHandleLocalStorageError) -> Self {
        match error {
            StorageAccessHandleLocalStorageError::InvalidState(error) => crate::Error::Dom(error),
            StorageAccessHandleLocalStorageError::Security(error) => crate::Error::Dom(error),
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
