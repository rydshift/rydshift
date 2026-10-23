// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// What `HtmlElementSetOuterText` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlElementSetOuterTextError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NoModificationAllowedError"))]
    NoModificationAllowed(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<HtmlElementSetOuterTextError> for crate::Error {
    fn from(error: HtmlElementSetOuterTextError) -> Self {
        match error {
            HtmlElementSetOuterTextError::NoModificationAllowed(error) => crate::Error::Dom(error),
            HtmlElementSetOuterTextError::HierarchyRequest(error) => crate::Error::Dom(error),
            HtmlElementSetOuterTextError::NotFound(error) => crate::Error::Dom(error),
            HtmlElementSetOuterTextError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `HtmlElementShowPopover` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlElementShowPopoverError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<HtmlElementShowPopoverError> for crate::Error {
    fn from(error: HtmlElementShowPopoverError) -> Self {
        match error {
            HtmlElementShowPopoverError::InvalidState(error) => crate::Error::Dom(error),
            HtmlElementShowPopoverError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `HtmlElementTogglePopover` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlElementTogglePopoverError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<HtmlElementTogglePopoverError> for crate::Error {
    fn from(error: HtmlElementTogglePopoverError) -> Self {
        match error {
            HtmlElementTogglePopoverError::InvalidState(error) => crate::Error::Dom(error),
            HtmlElementTogglePopoverError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `HtmlTableSectionElementInsertRow` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlTableSectionElementInsertRowError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<HtmlTableSectionElementInsertRowError> for crate::Error {
    fn from(error: HtmlTableSectionElementInsertRowError) -> Self {
        match error {
            HtmlTableSectionElementInsertRowError::IndexSize(error) => crate::Error::Dom(error),
            HtmlTableSectionElementInsertRowError::HierarchyRequest(error) => {
                crate::Error::Dom(error)
            }
            HtmlTableSectionElementInsertRowError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `HtmlTableRowElementInsertCell` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlTableRowElementInsertCellError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
}

impl From<HtmlTableRowElementInsertCellError> for crate::Error {
    fn from(error: HtmlTableRowElementInsertCellError) -> Self {
        match error {
            HtmlTableRowElementInsertCellError::IndexSize(error) => crate::Error::Dom(error),
            HtmlTableRowElementInsertCellError::HierarchyRequest(error) => crate::Error::Dom(error),
            HtmlTableRowElementInsertCellError::NotFound(error) => crate::Error::Dom(error),
        }
    }
}

/// What `HtmlInputElementSetRangeText` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlInputElementSetRangeTextError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<HtmlInputElementSetRangeTextError> for crate::Error {
    fn from(error: HtmlInputElementSetRangeTextError) -> Self {
        match error {
            HtmlInputElementSetRangeTextError::InvalidState(error) => crate::Error::Dom(error),
            HtmlInputElementSetRangeTextError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `HtmlInputElementShowPicker` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlInputElementShowPickerError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotAllowedError"))]
    NotAllowed(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<HtmlInputElementShowPickerError> for crate::Error {
    fn from(error: HtmlInputElementShowPickerError) -> Self {
        match error {
            HtmlInputElementShowPickerError::InvalidState(error) => crate::Error::Dom(error),
            HtmlInputElementShowPickerError::Security(error) => crate::Error::Dom(error),
            HtmlInputElementShowPickerError::NotAllowed(error) => crate::Error::Dom(error),
            HtmlInputElementShowPickerError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}

/// What `HtmlSelectElementSetValue` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum HtmlSelectElementSetValueError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "HierarchyRequestError"))]
    HierarchyRequest(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotSupportedError"))]
    NotSupported(DomException),
}

impl From<HtmlSelectElementSetValueError> for crate::Error {
    fn from(error: HtmlSelectElementSetValueError) -> Self {
        match error {
            HtmlSelectElementSetValueError::HierarchyRequest(error) => crate::Error::Dom(error),
            HtmlSelectElementSetValueError::NotFound(error) => crate::Error::Dom(error),
            HtmlSelectElementSetValueError::NotSupported(error) => crate::Error::Dom(error),
        }
    }
}
