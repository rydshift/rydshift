// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `CanvasRenderingContext2DCreateImageData` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CanvasRenderingContext2DCreateImageDataError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CanvasRenderingContext2DCreateImageDataError> for crate::web::Error {
    fn from(error: CanvasRenderingContext2DCreateImageDataError) -> Self {
        match error {
            CanvasRenderingContext2DCreateImageDataError::IndexSize(error) => {
                crate::web::Error::Dom(error)
            }
            CanvasRenderingContext2DCreateImageDataError::Type(error) => {
                crate::web::Error::Js(error)
            }
            CanvasRenderingContext2DCreateImageDataError::Range(error) => {
                crate::web::Error::Js(error)
            }
            CanvasRenderingContext2DCreateImageDataError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `CanvasRenderingContext2DGetImageData` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CanvasRenderingContext2DGetImageDataError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CanvasRenderingContext2DGetImageDataError> for crate::web::Error {
    fn from(error: CanvasRenderingContext2DGetImageDataError) -> Self {
        match error {
            CanvasRenderingContext2DGetImageDataError::IndexSize(error) => {
                crate::web::Error::Dom(error)
            }
            CanvasRenderingContext2DGetImageDataError::Security(error) => {
                crate::web::Error::Dom(error)
            }
            CanvasRenderingContext2DGetImageDataError::Type(error) => crate::web::Error::Js(error),
            CanvasRenderingContext2DGetImageDataError::Range(error) => crate::web::Error::Js(error),
            CanvasRenderingContext2DGetImageDataError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `CanvasGradientAddColorStop` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CanvasGradientAddColorStopError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<CanvasGradientAddColorStopError> for crate::web::Error {
    fn from(error: CanvasGradientAddColorStopError) -> Self {
        match error {
            CanvasGradientAddColorStopError::IndexSize(error) => crate::web::Error::Dom(error),
            CanvasGradientAddColorStopError::Syntax(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `OffscreenCanvasRenderingContext2DCreatePattern` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum OffscreenCanvasRenderingContext2DCreatePatternError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<OffscreenCanvasRenderingContext2DCreatePatternError> for crate::web::Error {
    fn from(error: OffscreenCanvasRenderingContext2DCreatePatternError) -> Self {
        match error {
            OffscreenCanvasRenderingContext2DCreatePatternError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            OffscreenCanvasRenderingContext2DCreatePatternError::Syntax(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `OffscreenCanvasRenderingContext2DCreateImageData` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum OffscreenCanvasRenderingContext2DCreateImageDataError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<OffscreenCanvasRenderingContext2DCreateImageDataError> for crate::web::Error {
    fn from(error: OffscreenCanvasRenderingContext2DCreateImageDataError) -> Self {
        match error {
            OffscreenCanvasRenderingContext2DCreateImageDataError::IndexSize(error) => {
                crate::web::Error::Dom(error)
            }
            OffscreenCanvasRenderingContext2DCreateImageDataError::Type(error) => {
                crate::web::Error::Js(error)
            }
            OffscreenCanvasRenderingContext2DCreateImageDataError::Range(error) => {
                crate::web::Error::Js(error)
            }
            OffscreenCanvasRenderingContext2DCreateImageDataError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `OffscreenCanvasRenderingContext2DGetImageData` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum OffscreenCanvasRenderingContext2DGetImageDataError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<OffscreenCanvasRenderingContext2DGetImageDataError> for crate::web::Error {
    fn from(error: OffscreenCanvasRenderingContext2DGetImageDataError) -> Self {
        match error {
            OffscreenCanvasRenderingContext2DGetImageDataError::IndexSize(error) => {
                crate::web::Error::Dom(error)
            }
            OffscreenCanvasRenderingContext2DGetImageDataError::Security(error) => {
                crate::web::Error::Dom(error)
            }
            OffscreenCanvasRenderingContext2DGetImageDataError::Type(error) => {
                crate::web::Error::Js(error)
            }
            OffscreenCanvasRenderingContext2DGetImageDataError::Range(error) => {
                crate::web::Error::Js(error)
            }
            OffscreenCanvasRenderingContext2DGetImageDataError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}

/// What `CustomElementRegistryDefine` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CustomElementRegistryDefineError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<CustomElementRegistryDefineError> for crate::web::Error {
    fn from(error: CustomElementRegistryDefineError) -> Self {
        match error {
            CustomElementRegistryDefineError::Type(error) => crate::web::Error::Js(error),
            CustomElementRegistryDefineError::Syntax(error) => crate::web::Error::Dom(error),
            CustomElementRegistryDefineError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}
