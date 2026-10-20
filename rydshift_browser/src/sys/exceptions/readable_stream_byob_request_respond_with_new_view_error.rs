// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// What `SelectionCollapse` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SelectionCollapseError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<SelectionCollapseError> for crate::Error {
    fn from(error: SelectionCollapseError) -> Self {
        match error {
            SelectionCollapseError::InvalidNodeType(error) => crate::Error::Dom(error),
            SelectionCollapseError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `SelectionExtend` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SelectionExtendError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
}

impl From<SelectionExtendError> for crate::Error {
    fn from(error: SelectionExtendError) -> Self {
        match error {
            SelectionExtendError::InvalidState(error) => crate::Error::Dom(error),
            SelectionExtendError::InvalidNodeType(error) => crate::Error::Dom(error),
            SelectionExtendError::IndexSize(error) => crate::Error::Dom(error),
        }
    }
}

/// What `SelectionSetBaseAndExtent` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum SelectionSetBaseAndExtentError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "IndexSizeError"))]
    IndexSize(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidNodeTypeError"))]
    InvalidNodeType(DomException),
}

impl From<SelectionSetBaseAndExtentError> for crate::Error {
    fn from(error: SelectionSetBaseAndExtentError) -> Self {
        match error {
            SelectionSetBaseAndExtentError::IndexSize(error) => crate::Error::Dom(error),
            SelectionSetBaseAndExtentError::InvalidNodeType(error) => crate::Error::Dom(error),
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

/// What `XrHitTestResultGetPose` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrHitTestResultGetPoseError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
}

impl From<XrHitTestResultGetPoseError> for crate::Error {
    fn from(error: XrHitTestResultGetPoseError) -> Self {
        match error {
            XrHitTestResultGetPoseError::InvalidState(error) => crate::Error::Dom(error),
            XrHitTestResultGetPoseError::Security(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XrRayConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrRayConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<XrRayConstructorError> for crate::Error {
    fn from(error: XrRayConstructorError) -> Self {
        match error {
            XrRayConstructorError::Type(error) => crate::Error::Js(error),
            XrRayConstructorError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}
