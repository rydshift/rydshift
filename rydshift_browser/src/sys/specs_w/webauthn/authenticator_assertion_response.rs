// What `webauthn` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AuthenticatorAssertionResponse`: [MDN](https://developer.mozilla.org/docs/Web/API/AuthenticatorAssertionResponse).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "AuthenticatorAssertionResponse"))]
pub struct AuthenticatorAssertionResponse {
    pub(in crate::sys) parent: AuthenticatorResponse,
}

impl std::ops::Deref for AuthenticatorAssertionResponse {
    type Target = AuthenticatorResponse;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &AuthenticatorResponse {
        &self.parent
    }
}

impl Clone for AuthenticatorAssertionResponse {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AuthenticatorAssertionResponse {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AuthenticatorAssertionResponse {}

impl Handle for AuthenticatorAssertionResponse {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AuthenticatorAssertionResponse {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "AuthenticatorAssertionResponse")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AuthenticatorAssertionResponse {
    /// `AuthenticatorAssertionResponse.authenticatorData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "authenticatorData"))]
    pub fn authenticator_data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `AuthenticatorAssertionResponse.signature`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "signature"))]
    pub fn signature(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `AuthenticatorAssertionResponse.userHandle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "userHandle"))]
    pub fn user_handle(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }
}

/// The dictionary `AuthenticationExtensionsClientOutputs`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsClientOutputs {
    #[cfg_attr(rydshift, rydshift::host(member = "credBlob"))]
    pub cred_blob: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "getCredBlob"))]
    pub get_cred_blob: Option<Vec<u8>>,
    #[cfg_attr(rydshift, rydshift::host(member = "hmacCreateSecret"))]
    pub hmac_create_secret: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "hmacGetSecret"))]
    pub hmac_get_secret: Option<HmacGetSecretOutput>,
    #[cfg_attr(rydshift, rydshift::host(member = "payment"))]
    pub payment: Option<AuthenticationExtensionsPaymentOutputs>,
    #[cfg_attr(rydshift, rydshift::host(member = "appid"))]
    pub appid: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "appidExclude"))]
    pub appid_exclude: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "credProps"))]
    pub cred_props: Option<CredentialPropertiesOutput>,
    #[cfg_attr(rydshift, rydshift::host(member = "prf"))]
    pub prf: Option<AuthenticationExtensionsPrfOutputs>,
    #[cfg_attr(rydshift, rydshift::host(member = "largeBlob"))]
    pub large_blob: Option<AuthenticationExtensionsLargeBlobOutputs>,
    #[cfg_attr(rydshift, rydshift::host(member = "remoteClientDataJSON"))]
    pub remote_client_data_json: Option<bool>,
}

/// The dictionary `PublicKeyCredentialCreationOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialCreationOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "rp"))]
    pub rp: PublicKeyCredentialRpEntity,
    #[cfg_attr(rydshift, rydshift::host(member = "user"))]
    pub user: PublicKeyCredentialUserEntity,
    #[cfg_attr(rydshift, rydshift::host(member = "challenge"))]
    pub challenge: Vec<u8>,
    #[cfg_attr(rydshift, rydshift::host(member = "pubKeyCredParams"))]
    pub pub_key_cred_params: Vec<PublicKeyCredentialParameters>,
    #[cfg_attr(rydshift, rydshift::host(member = "timeout"))]
    pub timeout: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "excludeCredentials"))]
    pub exclude_credentials: Option<Vec<PublicKeyCredentialDescriptor>>,
    #[cfg_attr(rydshift, rydshift::host(member = "authenticatorSelection"))]
    pub authenticator_selection: Option<AuthenticatorSelectionCriteria>,
    #[cfg_attr(rydshift, rydshift::host(member = "hints"))]
    pub hints: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "attestation"))]
    pub attestation: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "attestationFormats"))]
    pub attestation_formats: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "extensions"))]
    pub extensions: Option<AuthenticationExtensionsClientInputs>,
}

/// The dictionary `PublicKeyCredentialCreationOptionsJSON`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialCreationOptionsJson {
    #[cfg_attr(rydshift, rydshift::host(member = "rp"))]
    pub rp: PublicKeyCredentialRpEntity,
    #[cfg_attr(rydshift, rydshift::host(member = "user"))]
    pub user: PublicKeyCredentialUserEntityJson,
    #[cfg_attr(rydshift, rydshift::host(member = "challenge"))]
    pub challenge: String,
    #[cfg_attr(rydshift, rydshift::host(member = "pubKeyCredParams"))]
    pub pub_key_cred_params: Vec<PublicKeyCredentialParameters>,
    #[cfg_attr(rydshift, rydshift::host(member = "timeout"))]
    pub timeout: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "excludeCredentials"))]
    pub exclude_credentials: Option<Vec<PublicKeyCredentialDescriptorJson>>,
    #[cfg_attr(rydshift, rydshift::host(member = "authenticatorSelection"))]
    pub authenticator_selection: Option<AuthenticatorSelectionCriteria>,
    #[cfg_attr(rydshift, rydshift::host(member = "hints"))]
    pub hints: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "attestation"))]
    pub attestation: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "attestationFormats"))]
    pub attestation_formats: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "extensions"))]
    pub extensions: Option<AuthenticationExtensionsClientInputsJson>,
}

/// The dictionary `PublicKeyCredentialRequestOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialRequestOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "challenge"))]
    pub challenge: Vec<u8>,
    #[cfg_attr(rydshift, rydshift::host(member = "timeout"))]
    pub timeout: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "rpId"))]
    pub rp_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "allowCredentials"))]
    pub allow_credentials: Option<Vec<PublicKeyCredentialDescriptor>>,
    #[cfg_attr(rydshift, rydshift::host(member = "userVerification"))]
    pub user_verification: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "hints"))]
    pub hints: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "extensions"))]
    pub extensions: Option<AuthenticationExtensionsClientInputs>,
}

/// The dictionary `PublicKeyCredentialRequestOptionsJSON`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialRequestOptionsJson {
    #[cfg_attr(rydshift, rydshift::host(member = "challenge"))]
    pub challenge: String,
    #[cfg_attr(rydshift, rydshift::host(member = "timeout"))]
    pub timeout: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "rpId"))]
    pub rp_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "allowCredentials"))]
    pub allow_credentials: Option<Vec<PublicKeyCredentialDescriptorJson>>,
    #[cfg_attr(rydshift, rydshift::host(member = "userVerification"))]
    pub user_verification: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "hints"))]
    pub hints: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "extensions"))]
    pub extensions: Option<AuthenticationExtensionsClientInputsJson>,
}

/// The dictionary `UnknownCredentialOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct UnknownCredentialOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "rpId"))]
    pub rp_id: String,
    #[cfg_attr(rydshift, rydshift::host(member = "credentialId"))]
    pub credential_id: String,
}
