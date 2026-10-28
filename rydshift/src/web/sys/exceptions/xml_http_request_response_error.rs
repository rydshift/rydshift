// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `XmlHttpRequestResponse` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum XmlHttpRequestResponseError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(error = "RangeError"))]
    Range(JsError),
}

impl From<XmlHttpRequestResponseError> for crate::web::Error {
    fn from(error: XmlHttpRequestResponseError) -> Self {
        match error {
            XmlHttpRequestResponseError::Type(error) => crate::web::Error::Js(error),
            XmlHttpRequestResponseError::Range(error) => crate::web::Error::Js(error),
        }
    }
}

/// What `FormDataConstructor` throws.
#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum FormDataConstructorError {
    #[cfg_attr(rydshift, rydshift_tool::web(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "NotFoundError"))]
    NotFound(DomException),
    #[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<FormDataConstructorError> for crate::web::Error {
    fn from(error: FormDataConstructorError) -> Self {
        match error {
            FormDataConstructorError::Type(error) => crate::web::Error::Js(error),
            FormDataConstructorError::NotFound(error) => crate::web::Error::Dom(error),
            FormDataConstructorError::InvalidState(error) => crate::web::Error::Dom(error),
        }
    }
}
