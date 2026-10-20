// The exceptions the platform's operations throw.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// What `XrWebGlBindingGetViewSubImage` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum XrWebGlBindingGetViewSubImageError {
    #[cfg_attr(rydshift, rydshift::host(error = "TypeError"))]
    Type(JsError),
    #[cfg_attr(rydshift, rydshift::host(error = "RangeError"))]
    Range(JsError),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "InvalidStateError"))]
    InvalidState(DomException),
}

impl From<XrWebGlBindingGetViewSubImageError> for crate::Error {
    fn from(error: XrWebGlBindingGetViewSubImageError) -> Self {
        match error {
            XrWebGlBindingGetViewSubImageError::Type(error) => crate::Error::Js(error),
            XrWebGlBindingGetViewSubImageError::Range(error) => crate::Error::Js(error),
            XrWebGlBindingGetViewSubImageError::InvalidState(error) => crate::Error::Dom(error),
        }
    }
}

/// What `CryptoGetRandomValues` throws.
#[cfg_attr(rydshift, rydshift::host(exceptions))]
pub enum CryptoGetRandomValuesError {
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "TypeMismatchError"))]
    TypeMismatch(DomException),
    #[cfg_attr(rydshift, rydshift::host(dom_exception = "QuotaExceededError"))]
    QuotaExceededErrorException(DomException),
}

impl From<CryptoGetRandomValuesError> for crate::Error {
    fn from(error: CryptoGetRandomValuesError) -> Self {
        match error {
            CryptoGetRandomValuesError::TypeMismatch(error) => crate::Error::Dom(error),
            CryptoGetRandomValuesError::QuotaExceededErrorException(error) => {
                crate::Error::Dom(error)
            }
        }
    }
}
