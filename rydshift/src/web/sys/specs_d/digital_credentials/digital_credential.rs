// What `digital-credentials` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DigitalCredential`: [MDN](https://developer.mozilla.org/docs/Web/API/DigitalCredential).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DigitalCredential`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DigitalCredential"))]
pub struct DigitalCredential {
    pub(in crate::web::sys) parent: Credential,
}

impl std::ops::Deref for DigitalCredential {
    type Target = Credential;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Credential {
        &self.parent
    }
}

impl Clone for DigitalCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DigitalCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DigitalCredential {}

impl Handle for DigitalCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DigitalCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DigitalCredential"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DigitalCredential {
    /// `DigitalCredential.toJSON`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DigitalCredential.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }

    /// `DigitalCredential.protocol`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DigitalCredential.protocol`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "protocol"))]
    pub fn protocol(&self) -> JsValue {
        match self.absent {}
    }

    /// `DigitalCredential.data`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DigitalCredential.data`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> JsValue {
        match self.absent {}
    }

    /// `DigitalCredential.userAgentAllowsProtocol`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DigitalCredential.userAgentAllowsProtocol_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DigitalCredential.userAgentAllowsProtocol")
    )]
    pub fn user_agent_allows_protocol(
        scope: &Window,
        feature: crate::web::sys::features::DigitalCredential,
        protocol: &str,
    ) -> bool {
        let _ = (feature, protocol);
        match scope.absent {}
    }
}

/// The enumeration `DigitalCredentialPresentationProtocol`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DigitalCredentialPresentationProtocol {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "openid4vp-v1-unsigned"))]
    Openid4VpV1Unsigned,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "openid4vp-v1-signed"))]
    Openid4VpV1Signed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "openid4vp-v1-multisigned"))]
    Openid4VpV1Multisigned,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "org-iso-mdoc"))]
    OrgIsoMdoc,
}

/// The enumeration `DigitalCredentialIssuanceProtocol`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DigitalCredentialIssuanceProtocol {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "openid4vci-v1"))]
    Openid4VciV1,
}

/// The dictionary `DigitalCredentialRequestOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct DigitalCredentialRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requests"))]
    pub requests: Vec<DigitalCredentialGetRequest>,
}

/// The dictionary `DigitalCredentialCreationOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct DigitalCredentialCreationOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requests"))]
    pub requests: Vec<DigitalCredentialCreateRequest>,
}

/// The dictionary `DigitalCredentialGetRequest`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct DigitalCredentialGetRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "protocol"))]
    pub protocol: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "data"))]
    pub data: JsValue,
}

/// The dictionary `DigitalCredentialCreateRequest`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct DigitalCredentialCreateRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "protocol"))]
    pub protocol: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "data"))]
    pub data: JsValue,
}
