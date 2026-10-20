// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// What `ResponseConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ResponseConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ResponseConstructorError> for crate::Error {
    fn from(error: ResponseConstructorError) -> Self {
        match error {
            ResponseConstructorError::Type(error) => crate::Error::Js(error),
            ResponseConstructorError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ResponseRedirect` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ResponseRedirectError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ResponseRedirectError> for crate::Error {
    fn from(error: ResponseRedirectError) -> Self {
        match error {
            ResponseRedirectError::Type(error) => crate::Error::Js(error),
            ResponseRedirectError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ResponseJson` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ResponseJsonError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ResponseJsonError> for crate::Error {
    fn from(error: ResponseJsonError) -> Self {
        match error {
            ResponseJsonError::Type(error) => crate::Error::Js(error),
            ResponseJsonError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `HtmlOptionsCollectionSetLength` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlOptionsCollectionSetLengthError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<HtmlOptionsCollectionSetLengthError> for crate::Error {
    fn from(error: HtmlOptionsCollectionSetLengthError) -> Self {
        match error {
            HtmlOptionsCollectionSetLengthError::HierarchyRequest(error) => {
                crate::Error::Dom(error)
            }
            HtmlOptionsCollectionSetLengthError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `HtmlOptionsCollectionAdd` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlOptionsCollectionAddError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<HtmlOptionsCollectionAddError> for crate::Error {
    fn from(error: HtmlOptionsCollectionAddError) -> Self {
        match error {
            HtmlOptionsCollectionAddError::HierarchyRequest(error) => crate::Error::Dom(error),
            HtmlOptionsCollectionAddError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}
