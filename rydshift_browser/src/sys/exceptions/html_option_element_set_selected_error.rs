// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `HtmlOptionElementSetSelected` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlOptionElementSetSelectedError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<HtmlOptionElementSetSelectedError> for crate::Error {
    fn from(error: HtmlOptionElementSetSelectedError) -> Self {
        match error {
            HtmlOptionElementSetSelectedError::HierarchyRequest(error) => crate::Error::Dom(error),
            HtmlOptionElementSetSelectedError::NotFound(error) => crate::Error::Dom(error),
            HtmlOptionElementSetSelectedError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `HtmlTextAreaElementSetRangeText` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlTextAreaElementSetRangeTextError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<HtmlTextAreaElementSetRangeTextError> for crate::Error {
    fn from(error: HtmlTextAreaElementSetRangeTextError) -> Self {
        match error {
            HtmlTextAreaElementSetRangeTextError::InvalidState(error) => crate::Error::Dom(error),
            HtmlTextAreaElementSetRangeTextError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CanvasRenderingContext2DCreatePattern` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CanvasRenderingContext2DCreatePatternError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<CanvasRenderingContext2DCreatePatternError> for crate::Error {
    fn from(error: CanvasRenderingContext2DCreatePatternError) -> Self {
        match error {
            CanvasRenderingContext2DCreatePatternError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            CanvasRenderingContext2DCreatePatternError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CanvasRenderingContext2DCreateImageData` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CanvasRenderingContext2DCreateImageDataError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CanvasRenderingContext2DCreateImageDataError> for crate::Error {
    fn from(error: CanvasRenderingContext2DCreateImageDataError) -> Self {
        match error {
            CanvasRenderingContext2DCreateImageDataError::IndexSize(error) => {
                crate::Error::Dom(error)
            }
            CanvasRenderingContext2DCreateImageDataError::Type(error) => crate::Error::Js(error),
            CanvasRenderingContext2DCreateImageDataError::Range(error) => crate::Error::Js(error),
            CanvasRenderingContext2DCreateImageDataError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `CanvasRenderingContext2DGetImageData` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CanvasRenderingContext2DGetImageDataError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<CanvasRenderingContext2DGetImageDataError> for crate::Error {
    fn from(error: CanvasRenderingContext2DGetImageDataError) -> Self {
        match error {
            CanvasRenderingContext2DGetImageDataError::IndexSize(error) => crate::Error::Dom(error),
            CanvasRenderingContext2DGetImageDataError::Security(error) => crate::Error::Dom(error),
            CanvasRenderingContext2DGetImageDataError::Type(error) => crate::Error::Js(error),
            CanvasRenderingContext2DGetImageDataError::Range(error) => crate::Error::Js(error),
            CanvasRenderingContext2DGetImageDataError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `CanvasGradientAddColorStop` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CanvasGradientAddColorStopError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<CanvasGradientAddColorStopError> for crate::Error {
    fn from(error: CanvasGradientAddColorStopError) -> Self {
        match error {
            CanvasGradientAddColorStopError::IndexSize(error) => crate::Error::Dom(error),
            CanvasGradientAddColorStopError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `OffscreenCanvasRenderingContext2DCreatePattern` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum OffscreenCanvasRenderingContext2DCreatePatternError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<OffscreenCanvasRenderingContext2DCreatePatternError> for crate::Error {
    fn from(error: OffscreenCanvasRenderingContext2DCreatePatternError) -> Self {
        match error {
            OffscreenCanvasRenderingContext2DCreatePatternError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
            OffscreenCanvasRenderingContext2DCreatePatternError::Syntax(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}

/// What `OffscreenCanvasRenderingContext2DCreateImageData` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum OffscreenCanvasRenderingContext2DCreateImageDataError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<OffscreenCanvasRenderingContext2DCreateImageDataError> for crate::Error {
    fn from(error: OffscreenCanvasRenderingContext2DCreateImageDataError) -> Self {
        match error {
            OffscreenCanvasRenderingContext2DCreateImageDataError::IndexSize(error) => {
                crate::Error::Dom(error)
            }
            OffscreenCanvasRenderingContext2DCreateImageDataError::Type(error) => {
                crate::Error::Js(error)
            }
            OffscreenCanvasRenderingContext2DCreateImageDataError::Range(error) => {
                crate::Error::Js(error)
            }
            OffscreenCanvasRenderingContext2DCreateImageDataError::InvalidState(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}
