// What `fedcm` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `IdentityProvider`: [MDN](https://developer.mozilla.org/docs/Web/API/IdentityProvider).
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityProvider`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IdentityProvider"))]
pub struct IdentityProvider {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for IdentityProvider {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdentityProvider {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdentityProvider {}

impl Handle for IdentityProvider {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdentityProvider {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IdentityProvider"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdentityProvider {
    /// `IdentityProvider.close`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityProvider.close_static`).
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "IdentityProvider.close"))]
    pub fn close(scope: &Window, feature: crate::web::sys::features::IdentityProviderClose) {
        let _ = feature;
        match scope.absent {}
    }

    /// `IdentityProvider.resolve`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityProvider.resolve_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IdentityProvider.resolve", throws, promise)
    )]
    pub fn resolve(
        scope: &Window,
        feature: crate::web::sys::features::IdentityProviderResolve,
        token: &JsValue,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, token);
        match scope.absent {}
    }

    /// `IdentityProvider.resolve`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityProvider.resolve_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IdentityProvider.resolve", throws, promise)
    )]
    pub fn resolve_with_options(
        scope: &Window,
        feature: crate::web::sys::features::IdentityProviderResolve,
        token: &JsValue,
        options: &IdentityResolveOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, token, options);
        match scope.absent {}
    }

    /// `IdentityProvider.getUserInfo`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityProvider.getUserInfo_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IdentityProvider.getUserInfo", throws, promise)
    )]
    pub fn get_user_info(
        scope: &Window,
        feature: crate::web::sys::features::IdentityProvider,
        config: &IdentityProviderConfig,
    ) -> Promised<Result<Vec<IdentityUserInfo>, JsError>> {
        let _ = (feature, config);
        match scope.absent {}
    }
}

/// The dictionary `IdentityCredentialDisconnectOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct IdentityCredentialDisconnectOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "configURL"))]
    pub config_url: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clientId"))]
    pub client_id: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "accountHint"))]
    pub account_hint: String,
}

/// The dictionary `IdentityCredentialErrorInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdentityCredentialErrorInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "url"))]
    pub url: Option<String>,
}

/// The dictionary `IdentityResolveOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdentityResolveOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "accountId"))]
    pub account_id: Option<String>,
}

/// The dictionary `IdentityUserInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdentityUserInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "email"))]
    pub email: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "givenName"))]
    pub given_name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "picture"))]
    pub picture: Option<String>,
}

/// The dictionary `IdentityProviderConfig`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct IdentityProviderConfig {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "configURL"))]
    pub config_url: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clientId"))]
    pub client_id: String,
}

/// The dictionary `IdentityCredentialRequestOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct IdentityCredentialRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "providers"))]
    pub providers: Vec<IdentityProviderRequestOptions>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "context"))]
    pub context: Option<IdentityCredentialRequestOptionsContext>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mode"))]
    pub mode: Option<IdentityCredentialRequestOptionsMode>,
}

/// The dictionary `IdentityProviderRequestOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct IdentityProviderRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "configURL"))]
    pub config_url: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clientId"))]
    pub client_id: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "loginHint"))]
    pub login_hint: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "domainHint"))]
    pub domain_hint: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fields"))]
    pub fields: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "params"))]
    pub params: Option<JsValue>,
}

/// The enumeration `IdentityCredentialRequestOptionsContext`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IdentityCredentialRequestOptionsContext {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "signin"))]
    Signin,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "signup"))]
    Signup,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "use"))]
    Use,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "continue"))]
    Continue,
}
