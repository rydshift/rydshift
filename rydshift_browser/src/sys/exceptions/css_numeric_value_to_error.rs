// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `CssNumericValueTo` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssNumericValueToError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<CssNumericValueToError> for crate::Error {
    fn from(error: CssNumericValueToError) -> Self {
        match error {
            CssNumericValueToError::Syntax(error) => crate::Error::Dom(error),
            CssNumericValueToError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `CssNumericValueToSum` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssNumericValueToSumError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<CssNumericValueToSumError> for crate::Error {
    fn from(error: CssNumericValueToSumError) -> Self {
        match error {
            CssNumericValueToSumError::Syntax(error) => crate::Error::Dom(error),
            CssNumericValueToSumError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `CssMathSumConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CssMathSumConstructorError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<CssMathSumConstructorError> for crate::Error {
    fn from(error: CssMathSumConstructorError) -> Self {
        match error {
            CssMathSumConstructorError::Syntax(error) => crate::Error::Dom(error),
            CssMathSumConstructorError::Type(error) => crate::Error::Js(error),
        }
    }
}

/// What `XmlHttpRequestConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XmlHttpRequestConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<XmlHttpRequestConstructorError> for crate::Error {
    fn from(error: XmlHttpRequestConstructorError) -> Self {
        match error {
            XmlHttpRequestConstructorError::Type(error) => crate::Error::Js(error),
            XmlHttpRequestConstructorError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `XmlHttpRequestOpen` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XmlHttpRequestOpenError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<XmlHttpRequestOpenError> for crate::Error {
    fn from(error: XmlHttpRequestOpenError) -> Self {
        match error {
            XmlHttpRequestOpenError::InvalidState(error) => crate::Error::Dom(error),
            XmlHttpRequestOpenError::Syntax(error) => crate::Error::Dom(error),
            XmlHttpRequestOpenError::Security(error) => crate::Error::Dom(error),
            XmlHttpRequestOpenError::InvalidAccess(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XmlHttpRequestSetRequestHeader` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XmlHttpRequestSetRequestHeaderError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SyntaxError"))]
    Syntax(DomException),
}

impl From<XmlHttpRequestSetRequestHeaderError> for crate::Error {
    fn from(error: XmlHttpRequestSetRequestHeaderError) -> Self {
        match error {
            XmlHttpRequestSetRequestHeaderError::InvalidState(error) => crate::Error::Dom(error),
            XmlHttpRequestSetRequestHeaderError::Syntax(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XmlHttpRequestSetResponseType` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XmlHttpRequestSetResponseTypeError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidAccessError"))]
    InvalidAccess(DomException),
}

impl From<XmlHttpRequestSetResponseTypeError> for crate::Error {
    fn from(error: XmlHttpRequestSetResponseTypeError) -> Self {
        match error {
            XmlHttpRequestSetResponseTypeError::InvalidState(error) => crate::Error::Dom(error),
            XmlHttpRequestSetResponseTypeError::InvalidAccess(error) => crate::Error::Dom(error),
        }
    }
}

/// What `XmlHttpRequestResponse` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XmlHttpRequestResponseError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
}

impl From<XmlHttpRequestResponseError> for crate::Error {
    fn from(error: XmlHttpRequestResponseError) -> Self {
        match error {
            XmlHttpRequestResponseError::Type(error) => crate::Error::Js(error),
            XmlHttpRequestResponseError::Range(error) => crate::Error::Js(error),
        }
    }
}

/// What `FormDataConstructor` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FormDataConstructorError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<FormDataConstructorError> for crate::Error {
    fn from(error: FormDataConstructorError) -> Self {
        match error {
            FormDataConstructorError::Type(error) => crate::Error::Js(error),
            FormDataConstructorError::NotFound(error) => crate::Error::Dom(error),
            FormDataConstructorError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `FenceSetReportEventDataForAutomaticBeacons` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum FenceSetReportEventDataForAutomaticBeaconsError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "SecurityError"))]
    Security(DomException),
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
}

impl From<FenceSetReportEventDataForAutomaticBeaconsError> for crate::Error {
    fn from(error: FenceSetReportEventDataForAutomaticBeaconsError) -> Self {
        match error {
            FenceSetReportEventDataForAutomaticBeaconsError::Security(error) => {
                crate::Error::Dom(error)
            }
            FenceSetReportEventDataForAutomaticBeaconsError::Type(error) => crate::Error::Js(error),
        }
    }
}
