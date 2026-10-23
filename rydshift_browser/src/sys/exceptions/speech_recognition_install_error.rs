// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `SpeechRecognitionInstall` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SpeechRecognitionInstallError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<SpeechRecognitionInstallError> for crate::Error {
    fn from(error: SpeechRecognitionInstallError) -> Self {
        match error {
            SpeechRecognitionInstallError::InvalidState(error) => crate::Error::Dom(error),
            SpeechRecognitionInstallError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `ReadableStreamGetReader` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableStreamGetReaderError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamGetReaderError> for crate::Error {
    fn from(error: ReadableStreamGetReaderError) -> Self {
        match error {
            ReadableStreamGetReaderError::Type(error) => crate::Error::Js(error),
            ReadableStreamGetReaderError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ReadableStreamPipeThrough` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableStreamPipeThroughError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamPipeThroughError> for crate::Error {
    fn from(error: ReadableStreamPipeThroughError) -> Self {
        match error {
            ReadableStreamPipeThroughError::Type(error) => crate::Error::Js(error),
            ReadableStreamPipeThroughError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ReadableStreamDefaultControllerEnqueue` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableStreamDefaultControllerEnqueueError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamDefaultControllerEnqueueError> for crate::Error {
    fn from(error: ReadableStreamDefaultControllerEnqueueError) -> Self {
        match error {
            ReadableStreamDefaultControllerEnqueueError::Type(error) => crate::Error::Js(error),
            ReadableStreamDefaultControllerEnqueueError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ReadableByteStreamControllerByobRequest` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableByteStreamControllerByobRequestError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableByteStreamControllerByobRequestError> for crate::Error {
    fn from(error: ReadableByteStreamControllerByobRequestError) -> Self {
        match error {
            ReadableByteStreamControllerByobRequestError::Type(error) => crate::Error::Js(error),
            ReadableByteStreamControllerByobRequestError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ReadableStreamByobRequestRespond` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableStreamByobRequestRespondError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamByobRequestRespondError> for crate::Error {
    fn from(error: ReadableStreamByobRequestRespondError) -> Self {
        match error {
            ReadableStreamByobRequestRespondError::Type(error) => crate::Error::Js(error),
            ReadableStreamByobRequestRespondError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `ReadableStreamByobRequestRespondWithNewView` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum ReadableStreamByobRequestRespondWithNewViewError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamByobRequestRespondWithNewViewError> for crate::Error {
    fn from(error: ReadableStreamByobRequestRespondWithNewViewError) -> Self {
        match error {
            ReadableStreamByobRequestRespondWithNewViewError::Type(error) => {
                crate::Error::Js(error)
            }
            ReadableStreamByobRequestRespondWithNewViewError::Range(error) => {
                crate::Error::Js(error)
            }
        }
    }
}

/// What `WritableStreamGetWriter` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum WritableStreamGetWriterError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<WritableStreamGetWriterError> for crate::Error {
    fn from(error: WritableStreamGetWriterError) -> Self {
        match error {
            WritableStreamGetWriterError::Type(error) => crate::Error::Js(error),
            WritableStreamGetWriterError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `TransformStreamDefaultControllerEnqueue` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum TransformStreamDefaultControllerEnqueueError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<TransformStreamDefaultControllerEnqueueError> for crate::Error {
    fn from(error: TransformStreamDefaultControllerEnqueueError) -> Self {
        match error {
            TransformStreamDefaultControllerEnqueueError::Type(error) => crate::Error::Js(error),
            TransformStreamDefaultControllerEnqueueError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `UsbConfigurationConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum UsbConfigurationConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<UsbConfigurationConstructorError> for crate::Error {
    fn from(error: UsbConfigurationConstructorError) -> Self {
        match error {
            UsbConfigurationConstructorError::Type(error) => crate::Error::Js(error),
            UsbConfigurationConstructorError::Range(error) => crate::Error::Js(error),
        }
    }
}
