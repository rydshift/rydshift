// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `ReadableStreamDefaultControllerEnqueue` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ReadableStreamDefaultControllerEnqueueError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamDefaultControllerEnqueueError> for crate::web::Error {
    fn from(error: ReadableStreamDefaultControllerEnqueueError) -> Self {
        match error {
            ReadableStreamDefaultControllerEnqueueError::Type(error) => {
                crate::web::Error::Js(error)
            }
            ReadableStreamDefaultControllerEnqueueError::Range(error) => {
                crate::web::Error::Js(error)
            }
        }
    }
}

/// What `ReadableByteStreamControllerByobRequest` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ReadableByteStreamControllerByobRequestError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableByteStreamControllerByobRequestError> for crate::web::Error {
    fn from(error: ReadableByteStreamControllerByobRequestError) -> Self {
        match error {
            ReadableByteStreamControllerByobRequestError::Type(error) => {
                crate::web::Error::Js(error)
            }
            ReadableByteStreamControllerByobRequestError::Range(error) => {
                crate::web::Error::Js(error)
            }
        }
    }
}

/// What `ReadableStreamByobRequestRespond` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ReadableStreamByobRequestRespondError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamByobRequestRespondError> for crate::web::Error {
    fn from(error: ReadableStreamByobRequestRespondError) -> Self {
        match error {
            ReadableStreamByobRequestRespondError::Type(error) => crate::web::Error::Js(error),
            ReadableStreamByobRequestRespondError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ReadableStreamByobRequestRespondWithNewView` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ReadableStreamByobRequestRespondWithNewViewError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamByobRequestRespondWithNewViewError> for crate::web::Error {
    fn from(error: ReadableStreamByobRequestRespondWithNewViewError) -> Self {
        match error {
            ReadableStreamByobRequestRespondWithNewViewError::Type(error) => {
                crate::web::Error::Js(error)
            }
            ReadableStreamByobRequestRespondWithNewViewError::Range(error) => {
                crate::web::Error::Js(error)
            }
        }
    }
}

/// What `WritableStreamGetWriter` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum WritableStreamGetWriterError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<WritableStreamGetWriterError> for crate::web::Error {
    fn from(error: WritableStreamGetWriterError) -> Self {
        match error {
            WritableStreamGetWriterError::Type(error) => crate::web::Error::Js(error),
            WritableStreamGetWriterError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `TransformStreamDefaultControllerEnqueue` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum TransformStreamDefaultControllerEnqueueError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<TransformStreamDefaultControllerEnqueueError> for crate::web::Error {
    fn from(error: TransformStreamDefaultControllerEnqueueError) -> Self {
        match error {
            TransformStreamDefaultControllerEnqueueError::Type(error) => {
                crate::web::Error::Js(error)
            }
            TransformStreamDefaultControllerEnqueueError::Range(error) => {
                crate::web::Error::Js(error)
            }
        }
    }
}

/// What `UsbConfigurationConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum UsbConfigurationConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<UsbConfigurationConstructorError> for crate::web::Error {
    fn from(error: UsbConfigurationConstructorError) -> Self {
        match error {
            UsbConfigurationConstructorError::Type(error) => crate::web::Error::Js(error),
            UsbConfigurationConstructorError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `UsbInterfaceConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum UsbInterfaceConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<UsbInterfaceConstructorError> for crate::web::Error {
    fn from(error: UsbInterfaceConstructorError) -> Self {
        match error {
            UsbInterfaceConstructorError::Type(error) => crate::web::Error::Js(error),
            UsbInterfaceConstructorError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `UsbAlternateInterfaceConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum UsbAlternateInterfaceConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<UsbAlternateInterfaceConstructorError> for crate::web::Error {
    fn from(error: UsbAlternateInterfaceConstructorError) -> Self {
        match error {
            UsbAlternateInterfaceConstructorError::Type(error) => crate::web::Error::Js(error),
            UsbAlternateInterfaceConstructorError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `AudioDecoderConfigure` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum AudioDecoderConfigureError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<AudioDecoderConfigureError> for crate::web::Error {
    fn from(error: AudioDecoderConfigureError) -> Self {
        match error {
            AudioDecoderConfigureError::Type(error) => crate::web::Error::Js(error),
            AudioDecoderConfigureError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}
