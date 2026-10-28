// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `HtmlTableSectionElementInsertRow` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlTableSectionElementInsertRowError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<HtmlTableSectionElementInsertRowError> for crate::web::Error {
    fn from(error: HtmlTableSectionElementInsertRowError) -> Self {
        match error {
            HtmlTableSectionElementInsertRowError::IndexSize(error) => {
                crate::web::Error::Dom(error)
            }
            HtmlTableSectionElementInsertRowError::HierarchyRequest(error) => {
                crate::web::Error::Dom(error)
            }
            HtmlTableSectionElementInsertRowError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlTableRowElementInsertCell` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlTableRowElementInsertCellError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<HtmlTableRowElementInsertCellError> for crate::web::Error {
    fn from(error: HtmlTableRowElementInsertCellError) -> Self {
        match error {
            HtmlTableRowElementInsertCellError::IndexSize(error) => crate::web::Error::Dom(error),
            HtmlTableRowElementInsertCellError::HierarchyRequest(error) => {
                crate::web::Error::Dom(error)
            }
            HtmlTableRowElementInsertCellError::NotFound(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlInputElementSetRangeText` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlInputElementSetRangeTextError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<HtmlInputElementSetRangeTextError> for crate::web::Error {
    fn from(error: HtmlInputElementSetRangeTextError) -> Self {
        match error {
            HtmlInputElementSetRangeTextError::InvalidState(error) => crate::web::Error::Dom(error),
            HtmlInputElementSetRangeTextError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlInputElementShowPicker` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlInputElementShowPickerError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<HtmlInputElementShowPickerError> for crate::web::Error {
    fn from(error: HtmlInputElementShowPickerError) -> Self {
        match error {
            HtmlInputElementShowPickerError::InvalidState(error) => crate::web::Error::Dom(error),
            HtmlInputElementShowPickerError::Security(error) => crate::web::Error::Dom(error),
            HtmlInputElementShowPickerError::NotAllowed(error) => crate::web::Error::Dom(error),
            HtmlInputElementShowPickerError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlSelectElementSetValue` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlSelectElementSetValueError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<HtmlSelectElementSetValueError> for crate::web::Error {
    fn from(error: HtmlSelectElementSetValueError) -> Self {
        match error {
            HtmlSelectElementSetValueError::HierarchyRequest(error) => {
                crate::web::Error::Dom(error)
            }
            HtmlSelectElementSetValueError::NotFound(error) => crate::web::Error::Dom(error),
            HtmlSelectElementSetValueError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlOptionElementSetSelected` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlOptionElementSetSelectedError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<HtmlOptionElementSetSelectedError> for crate::web::Error {
    fn from(error: HtmlOptionElementSetSelectedError) -> Self {
        match error {
            HtmlOptionElementSetSelectedError::HierarchyRequest(error) => {
                crate::web::Error::Dom(error)
            }
            HtmlOptionElementSetSelectedError::NotFound(error) => crate::web::Error::Dom(error),
            HtmlOptionElementSetSelectedError::NotSupported(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `HtmlTextAreaElementSetRangeText` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum HtmlTextAreaElementSetRangeTextError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<HtmlTextAreaElementSetRangeTextError> for crate::web::Error {
    fn from(error: HtmlTextAreaElementSetRangeTextError) -> Self {
        match error {
            HtmlTextAreaElementSetRangeTextError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            HtmlTextAreaElementSetRangeTextError::IndexSize(error) => crate::web::Error::Dom(error),
        }
    }
}

/// What `CanvasRenderingContext2DCreatePattern` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum CanvasRenderingContext2DCreatePatternError {
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<CanvasRenderingContext2DCreatePatternError> for crate::web::Error {
    fn from(error: CanvasRenderingContext2DCreatePatternError) -> Self {
        match error {
            CanvasRenderingContext2DCreatePatternError::InvalidState(error) => {
                crate::web::Error::Dom(error)
            }
            CanvasRenderingContext2DCreatePatternError::Syntax(error) => {
                crate::web::Error::Dom(error)
            }
        }
    }
}
