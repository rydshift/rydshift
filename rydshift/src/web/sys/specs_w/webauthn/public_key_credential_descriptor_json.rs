// What `webauthn` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `PublicKeyCredentialDescriptorJSON`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PublicKeyCredentialDescriptorJson {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "transports"))]
    pub transports: Option<Vec<String>>,
}

/// The dictionary `AuthenticationExtensionsClientInputsJSON`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsClientInputsJson {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "appid"))]
    pub appid: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "appidExclude"))]
    pub appid_exclude: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "credProps"))]
    pub cred_props: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "prf"))]
    pub prf: Option<AuthenticationExtensionsPrfInputsJson>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "largeBlob"))]
    pub large_blob: Option<AuthenticationExtensionsLargeBlobInputsJson>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "remoteClientDataJSON"))]
    pub remote_client_data_json: Option<String>,
}

/// The dictionary `AuthenticationExtensionsPRFInputsJSON`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsPrfInputsJson {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "eval"))]
    pub eval: Option<AuthenticationExtensionsPrfValuesJson>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "evalByCredential"))]
    pub eval_by_credential: Option<Vec<(String, AuthenticationExtensionsPrfValuesJson)>>,
}

/// The dictionary `AuthenticationExtensionsLargeBlobInputsJSON`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsLargeBlobInputsJson {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "support"))]
    pub support: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "read"))]
    pub read: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "write"))]
    pub write: Option<String>,
}

/// The dictionary `AuthenticationExtensionsPRFValuesJSON`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct AuthenticationExtensionsPrfValuesJson {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "first"))]
    pub first: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "second"))]
    pub second: Option<String>,
}
