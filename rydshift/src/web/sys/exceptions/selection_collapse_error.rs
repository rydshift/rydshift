// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `SelectionCollapse` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SelectionCollapseError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<SelectionCollapseError> for crate::web::Error {
    fn from(error: SelectionCollapseError) -> Self {
        match error {
            SelectionCollapseError::InvalidNodeType(error) => crate::web::Error::Dom(error),
            SelectionCollapseError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `SelectionExtend` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SelectionExtendError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<SelectionExtendError> for crate::web::Error {
    fn from(error: SelectionExtendError) -> Self {
        match error {
            SelectionExtendError::InvalidState(error) => crate::web::Error::Dom(error),
            SelectionExtendError::InvalidNodeType(error) => crate::web::Error::Dom(error),
            SelectionExtendError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `SelectionSetBaseAndExtent` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SelectionSetBaseAndExtentError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
}

impl From<SelectionSetBaseAndExtentError> for crate::web::Error {
    fn from(error: SelectionSetBaseAndExtentError) -> Self {
        match error {
            SelectionSetBaseAndExtentError::IndexSize(error) => crate::web::Error::Dom(error),
            SelectionSetBaseAndExtentError::InvalidNodeType(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `SerialPortReadable` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SerialPortReadableError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<SerialPortReadableError> for crate::web::Error {
    fn from(error: SerialPortReadableError) -> Self {
        match error {
            SerialPortReadableError::Type(error) => crate::web::Error::Js(error),
            SerialPortReadableError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `SerialPortSetSignals` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SerialPortSetSignalsError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NetworkError"))]
    Network(DomException),
}

impl From<SerialPortSetSignalsError> for crate::web::Error {
    fn from(error: SerialPortSetSignalsError) -> Self {
        match error {
            SerialPortSetSignalsError::InvalidState(error) => crate::web::Error::Dom(error),
            SerialPortSetSignalsError::Type(error) => crate::web::Error::Js(error),
            SerialPortSetSignalsError::Network(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ServiceWorkerPostMessage` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ServiceWorkerPostMessageError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "DataCloneError"))]
    DataClone(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NetworkError"))]
    Network(DomException),
}

impl From<ServiceWorkerPostMessageError> for crate::web::Error {
    fn from(error: ServiceWorkerPostMessageError) -> Self {
        match error {
            ServiceWorkerPostMessageError::DataClone(error) => crate::web::Error::Dom(error),
            ServiceWorkerPostMessageError::Network(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `SpeechRecognitionAvailable` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SpeechRecognitionAvailableError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<SpeechRecognitionAvailableError> for crate::web::Error {
    fn from(error: SpeechRecognitionAvailableError) -> Self {
        match error {
            SpeechRecognitionAvailableError::InvalidState(error) => crate::web::Error::Dom(error),
            SpeechRecognitionAvailableError::Syntax(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `SpeechRecognitionInstall` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum SpeechRecognitionInstallError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<SpeechRecognitionInstallError> for crate::web::Error {
    fn from(error: SpeechRecognitionInstallError) -> Self {
        match error {
            SpeechRecognitionInstallError::InvalidState(error) => crate::web::Error::Dom(error),
            SpeechRecognitionInstallError::Syntax(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `ReadableStreamGetReader` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ReadableStreamGetReaderError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamGetReaderError> for crate::web::Error {
    fn from(error: ReadableStreamGetReaderError) -> Self {
        match error {
            ReadableStreamGetReaderError::Type(error) => crate::web::Error::Js(error),
            ReadableStreamGetReaderError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `ReadableStreamPipeThrough` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum ReadableStreamPipeThroughError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<ReadableStreamPipeThroughError> for crate::web::Error {
    fn from(error: ReadableStreamPipeThroughError) -> Self {
        match error {
            ReadableStreamPipeThroughError::Type(error) => crate::web::Error::Js(error),
            ReadableStreamPipeThroughError::Range(error) => crate::web::Error::Js(error),
        }
    }
}
