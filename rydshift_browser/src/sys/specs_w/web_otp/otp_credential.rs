// What `web-otp` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `OTPCredential`: [MDN](https://developer.mozilla.org/docs/Web/API/OTPCredential).
/// Shipped by Blink, not by every engine (browser-compat-data `api.OTPCredential`).
#[cfg_attr(rydshift, rydshift::host(interface = "OTPCredential"))]
pub struct OtpCredential {
    pub(in crate::sys) parent: Credential,
}

impl std::ops::Deref for OtpCredential {
    type Target = Credential;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Credential {
        &self.parent
    }
}

impl Clone for OtpCredential {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OtpCredential {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OtpCredential {}

impl Handle for OtpCredential {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for OtpCredential {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "OTPCredential"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl OtpCredential {
    /// `OTPCredential.code`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.OTPCredential.code`).
    #[cfg_attr(rydshift, rydshift::host(getter = "code"))]
    pub fn code(&self) -> String {
        match self.absent {}
    }
}

/// The dictionary `OTPCredentialRequestOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct OtpCredentialRequestOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "transport"))]
    pub transport: Option<Vec<OtpCredentialTransportType>>,
}

/// The enumeration `OTPCredentialTransportType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OtpCredentialTransportType {
    #[cfg_attr(rydshift, rydshift::host(value = "sms"))]
    Sms,
}
