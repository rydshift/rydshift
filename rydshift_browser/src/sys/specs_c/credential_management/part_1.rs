// What `credential-management` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PasswordCredential {
    /// `new PasswordCredential(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PasswordCredential.PasswordCredential`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "PasswordCredential", throws))]
    pub fn new_with_html_form_element(
        scope: &Window,
        feature: crate::features::PasswordCredential,
        form: &HtmlFormElement,
    ) -> Result<PasswordCredential, TypeError> {
        let _ = (feature, form);
        match scope.absent {}
    }

    /// `new PasswordCredential(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PasswordCredential.PasswordCredential`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "PasswordCredential", throws))]
    pub fn new_with_password_credential_data(
        scope: &Window,
        feature: crate::features::PasswordCredential,
        data: &PasswordCredentialData,
    ) -> Result<PasswordCredential, TypeError> {
        let _ = (feature, data);
        match scope.absent {}
    }

    /// `PasswordCredential.password`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PasswordCredential.password`).
    #[cfg_attr(rydshift, rydshift::host(getter = "password"))]
    pub fn password(&self, feature: crate::features::PasswordCredentialPassword) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `PasswordCredential.name`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PasswordCredential.name`).
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `PasswordCredential.iconURL`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PasswordCredential.iconURL`).
    #[cfg_attr(rydshift, rydshift::host(getter = "iconURL"))]
    pub fn icon_url(&self) -> String {
        match self.absent {}
    }
}

/// `FederatedCredential`: [MDN](https://developer.mozilla.org/docs/Web/API/FederatedCredential).
/// Shipped by Blink, not by every engine (browser-compat-data `api.FederatedCredential`).
#[cfg_attr(rydshift, rydshift::host(interface = "FederatedCredential"))]
pub struct FederatedCredential {
    pub(in crate::sys) parent: Credential,
}

impl std::ops::Deref for FederatedCredential {
    type Target = Credential;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Credential {
        &self.parent
    }
}

impl Clone for FederatedCredential {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FederatedCredential {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FederatedCredential {}

impl Handle for FederatedCredential {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FederatedCredential {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FederatedCredential"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FederatedCredential {
    /// `new FederatedCredential(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FederatedCredential.FederatedCredential`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "FederatedCredential", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::features::FederatedCredential,
        data: &FederatedCredentialInit,
    ) -> Result<FederatedCredential, TypeError> {
        let _ = (feature, data);
        match scope.absent {}
    }

    /// `FederatedCredential.provider`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FederatedCredential.provider`).
    #[cfg_attr(rydshift, rydshift::host(getter = "provider"))]
    pub fn provider(&self) -> String {
        match self.absent {}
    }

    /// `FederatedCredential.protocol`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FederatedCredential.protocol`).
    #[cfg_attr(rydshift, rydshift::host(getter = "protocol"))]
    pub fn protocol(&self) -> Option<String> {
        match self.absent {}
    }

    /// `FederatedCredential.name`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FederatedCredential.name`).
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `FederatedCredential.iconURL`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FederatedCredential.iconURL`).
    #[cfg_attr(rydshift, rydshift::host(getter = "iconURL"))]
    pub fn icon_url(&self) -> String {
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.credentials`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "credentials"))]
    pub fn credentials(&self) -> CredentialsContainer {
        match self.absent {}
    }
}

/// The dictionary `CredentialRequestOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CredentialRequestOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "mediation"))]
    pub mediation: Option<CredentialMediationRequirement>,
    #[cfg_attr(rydshift, rydshift::host(member = "uiMode"))]
    pub ui_mode: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift::host(member = "digital"))]
    pub digital: Option<DigitalCredentialRequestOptions>,
    #[cfg_attr(rydshift, rydshift::host(member = "publicKey"))]
    pub public_key: Option<PublicKeyCredentialRequestOptions>,
    #[cfg_attr(rydshift, rydshift::host(member = "identity"))]
    pub identity: Option<IdentityCredentialRequestOptions>,
    #[cfg_attr(rydshift, rydshift::host(member = "otp"))]
    pub otp: Option<OtpCredentialRequestOptions>,
    #[cfg_attr(rydshift, rydshift::host(member = "password"))]
    pub password: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "federated"))]
    pub federated: Option<FederatedCredentialRequestOptions>,
}

/// The dictionary `CredentialCreationOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CredentialCreationOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "mediation"))]
    pub mediation: Option<CredentialMediationRequirement>,
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift::host(member = "digital"))]
    pub digital: Option<DigitalCredentialCreationOptions>,
    #[cfg_attr(rydshift, rydshift::host(member = "publicKey"))]
    pub public_key: Option<PublicKeyCredentialCreationOptions>,
    #[cfg_attr(rydshift, rydshift::host(member = "password"))]
    pub password: Option<PasswordCredentialInit>,
    #[cfg_attr(rydshift, rydshift::host(member = "federated"))]
    pub federated: Option<FederatedCredentialInit>,
}
