// What `webauthn` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PublicKeyCredential`: [MDN](https://developer.mozilla.org/docs/Web/API/PublicKeyCredential).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PublicKeyCredential"))]
pub struct PublicKeyCredential {
    pub(in crate::web::sys) parent: Credential,
}

impl std::ops::Deref for PublicKeyCredential {
    type Target = Credential;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Credential {
        &self.parent
    }
}

impl Clone for PublicKeyCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PublicKeyCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PublicKeyCredential {}

impl Handle for PublicKeyCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PublicKeyCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PublicKeyCredential"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PublicKeyCredential {
    /// `PublicKeyCredential.rawId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rawId"))]
    pub fn raw_id(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `PublicKeyCredential.response`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "response"))]
    pub fn response(&self) -> AuthenticatorResponse {
        match self.absent {}
    }

    /// `PublicKeyCredential.authenticatorAttachment`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "authenticatorAttachment"))]
    pub fn authenticator_attachment(&self) -> Option<String> {
        match self.absent {}
    }

    /// `PublicKeyCredential.getClientExtensionResults`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getClientExtensionResults"))]
    pub fn get_client_extension_results(&self) -> AuthenticationExtensionsClientOutputs {
        match self.absent {}
    }

    /// `PublicKeyCredential.isConditionalMediationAvailable`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "PublicKeyCredential.isConditionalMediationAvailable",
            throws,
            promise
        )
    )]
    pub fn is_conditional_mediation_available(scope: &Window) -> Promised<Result<bool, JsError>> {
        match scope.absent {}
    }

    /// `PublicKeyCredential.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON", throws))]
    pub fn to_json(
        &self,
        feature: crate::web::sys::features::PublicKeyCredentialToJson,
    ) -> Result<JsValue, JsError> {
        let _ = feature;
        match self.absent {}
    }

    /// `PublicKeyCredential.isUserVerifyingPlatformAuthenticatorAvailable`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "PublicKeyCredential.isUserVerifyingPlatformAuthenticatorAvailable",
            throws,
            promise
        )
    )]
    pub fn is_user_verifying_platform_authenticator_available(
        scope: &Window,
    ) -> Promised<Result<bool, JsError>> {
        match scope.absent {}
    }

    /// `PublicKeyCredential.getClientCapabilities`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.getClientCapabilities_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "PublicKeyCredential.getClientCapabilities",
            throws,
            promise
        )
    )]
    pub fn get_client_capabilities(
        scope: &Window,
        feature: crate::web::sys::features::PublicKeyCredentialGetClientCapabilities,
    ) -> Promised<Result<Vec<(String, bool)>, JsError>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `PublicKeyCredential.parseCreationOptionsFromJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.parseCreationOptionsFromJSON_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "PublicKeyCredential.parseCreationOptionsFromJSON",
            throws
        )
    )]
    pub fn parse_creation_options_from_json(
        scope: &Window,
        feature: crate::web::sys::features::PublicKeyCredentialParseCreationOptionsFromJson,
        options: &PublicKeyCredentialCreationOptionsJson,
    ) -> Result<PublicKeyCredentialCreationOptions, JsError> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `PublicKeyCredential.parseRequestOptionsFromJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.parseRequestOptionsFromJSON_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "PublicKeyCredential.parseRequestOptionsFromJSON",
            throws
        )
    )]
    pub fn parse_request_options_from_json(
        scope: &Window,
        feature: crate::web::sys::features::PublicKeyCredentialParseRequestOptionsFromJson,
        options: &PublicKeyCredentialRequestOptionsJson,
    ) -> Result<PublicKeyCredentialRequestOptions, JsError> {
        let _ = (feature, options);
        match scope.absent {}
    }
}
