// What `webauthn` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PublicKeyCredential {
    /// `PublicKeyCredential.signalUnknownCredential`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.signalUnknownCredential_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "PublicKeyCredential.signalUnknownCredential",
            throws,
            promise
        )
    )]
    pub fn signal_unknown_credential(
        scope: &Window,
        feature: crate::web::sys::features::PublicKeyCredentialSignalUnknownCredential,
        options: &UnknownCredentialOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `PublicKeyCredential.signalAllAcceptedCredentials`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.signalAllAcceptedCredentials_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "PublicKeyCredential.signalAllAcceptedCredentials",
            throws,
            promise
        )
    )]
    pub fn signal_all_accepted_credentials(
        scope: &Window,
        feature: crate::web::sys::features::PublicKeyCredentialSignalAllAcceptedCredentials,
        options: &AllAcceptedCredentialsOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `PublicKeyCredential.signalCurrentUserDetails`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.signalCurrentUserDetails_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "PublicKeyCredential.signalCurrentUserDetails",
            throws,
            promise
        )
    )]
    pub fn signal_current_user_details(
        scope: &Window,
        feature: crate::web::sys::features::PublicKeyCredentialSignalCurrentUserDetails,
        options: &CurrentUserDetailsOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }
}

/// `AuthenticatorResponse`: [MDN](https://developer.mozilla.org/docs/Web/API/AuthenticatorResponse).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AuthenticatorResponse"))]
pub struct AuthenticatorResponse {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AuthenticatorResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AuthenticatorResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AuthenticatorResponse {}

impl Handle for AuthenticatorResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AuthenticatorResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AuthenticatorResponse"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AuthenticatorResponse {
    /// `AuthenticatorResponse.clientDataJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clientDataJSON"))]
    pub fn client_data_json(&self) -> Vec<u8> {
        match self.absent {}
    }
}

/// `AuthenticatorAttestationResponse`: [MDN](https://developer.mozilla.org/docs/Web/API/AuthenticatorAttestationResponse).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "AuthenticatorAttestationResponse")
)]
pub struct AuthenticatorAttestationResponse {
    pub(in crate::web::sys) parent: AuthenticatorResponse,
}

impl std::ops::Deref for AuthenticatorAttestationResponse {
    type Target = AuthenticatorResponse;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AuthenticatorResponse {
        &self.parent
    }
}

impl Clone for AuthenticatorAttestationResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AuthenticatorAttestationResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AuthenticatorAttestationResponse {}

impl Handle for AuthenticatorAttestationResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AuthenticatorAttestationResponse {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "AuthenticatorAttestationResponse")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AuthenticatorAttestationResponse {
    /// `AuthenticatorAttestationResponse.attestationObject`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "attestationObject"))]
    pub fn attestation_object(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `AuthenticatorAttestationResponse.getTransports`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTransports"))]
    pub fn get_transports(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AuthenticatorAttestationResponse.getAuthenticatorData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAuthenticatorData", throws))]
    pub fn get_authenticator_data(&self) -> Result<Vec<u8>, JsError> {
        match self.absent {}
    }

    /// `AuthenticatorAttestationResponse.getPublicKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPublicKey", throws))]
    pub fn get_public_key(&self) -> Result<Option<Vec<u8>>, JsError> {
        match self.absent {}
    }

    /// `AuthenticatorAttestationResponse.getPublicKeyAlgorithm`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPublicKeyAlgorithm", throws))]
    pub fn get_public_key_algorithm(&self) -> Result<i32, JsError> {
        match self.absent {}
    }
}
