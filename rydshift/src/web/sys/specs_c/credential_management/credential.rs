// What `credential-management` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Credential`: [MDN](https://developer.mozilla.org/docs/Web/API/Credential).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Credential"))]
pub struct Credential {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Credential {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Credential {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Credential {}

impl Handle for Credential {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Credential {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Credential"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Credential {
    /// `Credential.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `Credential.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `Credential.isConditionalMediationAvailable`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Credential.isConditionalMediationAvailable_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Credential.isConditionalMediationAvailable", promise)
    )]
    pub fn is_conditional_mediation_available(
        scope: &Window,
        feature: crate::web::sys::features::CredentialIsConditionalMediationAvailable,
    ) -> Promised<bool> {
        let _ = feature;
        match scope.absent {}
    }
}

/// `CredentialsContainer`: [MDN](https://developer.mozilla.org/docs/Web/API/CredentialsContainer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CredentialsContainer"))]
pub struct CredentialsContainer {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CredentialsContainer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CredentialsContainer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CredentialsContainer {}

impl Handle for CredentialsContainer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CredentialsContainer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CredentialsContainer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CredentialsContainer {
    /// `CredentialsContainer.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws, promise))]
    pub fn get(&self) -> Promised<Result<Option<Credential>, JsError>> {
        match self.absent {}
    }

    /// `CredentialsContainer.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws, promise))]
    pub fn get_with_options(
        &self,
        options: &CredentialRequestOptions,
    ) -> Promised<Result<Option<Credential>, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `CredentialsContainer.store`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "store", throws, promise))]
    pub fn store(&self, credential: &Credential) -> Promised<Result<(), JsError>> {
        let _ = credential;
        match self.absent {}
    }

    /// `CredentialsContainer.create`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "create", throws, promise))]
    pub fn create(&self) -> Promised<Result<Option<Credential>, JsError>> {
        match self.absent {}
    }

    /// `CredentialsContainer.create`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "create", throws, promise))]
    pub fn create_with_options(
        &self,
        options: &CredentialCreationOptions,
    ) -> Promised<Result<Option<Credential>, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `CredentialsContainer.preventSilentAccess`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "preventSilentAccess", throws, promise)
    )]
    pub fn prevent_silent_access(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }
}

/// `PasswordCredential`: [MDN](https://developer.mozilla.org/docs/Web/API/PasswordCredential).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PasswordCredential`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PasswordCredential"))]
pub struct PasswordCredential {
    pub(in crate::web::sys) parent: Credential,
}

impl std::ops::Deref for PasswordCredential {
    type Target = Credential;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Credential {
        &self.parent
    }
}

impl Clone for PasswordCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PasswordCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PasswordCredential {}

impl Handle for PasswordCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PasswordCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PasswordCredential"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
