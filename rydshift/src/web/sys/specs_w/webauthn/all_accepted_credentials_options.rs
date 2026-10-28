// What `webauthn` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `AllAcceptedCredentialsOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct AllAcceptedCredentialsOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rpId"))]
    pub rp_id: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "userId"))]
    pub user_id: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "allAcceptedCredentialIds"))]
    pub all_accepted_credential_ids: Vec<String>,
}

/// The dictionary `CurrentUserDetailsOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct CurrentUserDetailsOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rpId"))]
    pub rp_id: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "userId"))]
    pub user_id: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayName"))]
    pub display_name: String,
}

/// The dictionary `CredentialPropertiesOutput`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CredentialPropertiesOutput {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rk"))]
    pub rk: Option<bool>,
}

/// The dictionary `AuthenticationExtensionsPRFOutputs`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsPrfOutputs {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "enabled"))]
    pub enabled: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "results"))]
    pub results: Option<AuthenticationExtensionsPrfValues>,
}

/// The dictionary `AuthenticationExtensionsLargeBlobOutputs`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsLargeBlobOutputs {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "supported"))]
    pub supported: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "blob"))]
    pub blob: Option<Vec<u8>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "written"))]
    pub written: Option<bool>,
}

/// The dictionary `PublicKeyCredentialRpEntity`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialRpEntity {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: Option<String>,
}

/// The dictionary `PublicKeyCredentialEntity`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialEntity {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
}

/// The dictionary `PublicKeyCredentialUserEntity`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialUserEntity {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: Vec<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayName"))]
    pub display_name: String,
}

/// The dictionary `PublicKeyCredentialParameters`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialParameters {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "alg"))]
    pub alg: i32,
}

/// The dictionary `PublicKeyCredentialDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: Vec<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "transports"))]
    pub transports: Option<Vec<String>>,
}

/// The dictionary `AuthenticatorSelectionCriteria`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticatorSelectionCriteria {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "authenticatorAttachment"))]
    pub authenticator_attachment: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "residentKey"))]
    pub resident_key: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requireResidentKey"))]
    pub require_resident_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "userVerification"))]
    pub user_verification: Option<String>,
}

/// The dictionary `AuthenticationExtensionsClientInputs`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsClientInputs {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "credentialProtectionPolicy"))]
    pub credential_protection_policy: Option<String>,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(member = "enforceCredentialProtectionPolicy")
    )]
    pub enforce_credential_protection_policy: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "credBlob"))]
    pub cred_blob: Option<Vec<u8>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "getCredBlob"))]
    pub get_cred_blob: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "minPinLength"))]
    pub min_pin_length: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pinComplexityPolicy"))]
    pub pin_complexity_policy: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hmacCreateSecret"))]
    pub hmac_create_secret: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hmacGetSecret"))]
    pub hmac_get_secret: Option<HmacGetSecretInput>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "payment"))]
    pub payment: Option<AuthenticationExtensionsPaymentInputs>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "appid"))]
    pub appid: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "appidExclude"))]
    pub appid_exclude: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "credProps"))]
    pub cred_props: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "prf"))]
    pub prf: Option<AuthenticationExtensionsPrfInputs>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "largeBlob"))]
    pub large_blob: Option<AuthenticationExtensionsLargeBlobInputs>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "remoteClientDataJSON"))]
    pub remote_client_data_json: Option<String>,
}

/// The dictionary `AuthenticationExtensionsPRFValues`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct AuthenticationExtensionsPrfValues {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "first"))]
    pub first: Vec<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "second"))]
    pub second: Option<Vec<u8>>,
}

/// The dictionary `AuthenticationExtensionsPRFInputs`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsPrfInputs {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "eval"))]
    pub eval: Option<AuthenticationExtensionsPrfValues>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "evalByCredential"))]
    pub eval_by_credential: Option<Vec<(String, AuthenticationExtensionsPrfValues)>>,
}

/// The dictionary `AuthenticationExtensionsLargeBlobInputs`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsLargeBlobInputs {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "support"))]
    pub support: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "read"))]
    pub read: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "write"))]
    pub write: Option<Vec<u8>>,
}

/// The dictionary `PublicKeyCredentialUserEntityJSON`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialUserEntityJson {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayName"))]
    pub display_name: String,
}
