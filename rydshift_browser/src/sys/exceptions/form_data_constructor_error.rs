// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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
