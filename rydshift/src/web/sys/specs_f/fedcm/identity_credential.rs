// What `fedcm` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `IdentityCredential`: [MDN](https://developer.mozilla.org/docs/Web/API/IdentityCredential).
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredential`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IdentityCredential"))]
pub struct IdentityCredential {
    pub(in crate::web::sys) parent: Credential,
}

impl std::ops::Deref for IdentityCredential {
    type Target = Credential;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Credential {
        &self.parent
    }
}

impl Clone for IdentityCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdentityCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdentityCredential {}

impl Handle for IdentityCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdentityCredential {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IdentityCredential"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdentityCredential {
    /// `IdentityCredential.disconnect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredential.disconnect_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IdentityCredential.disconnect", throws, promise)
    )]
    pub fn disconnect(
        scope: &Window,
        feature: crate::web::sys::features::IdentityCredentialDisconnect,
        options: &IdentityCredentialDisconnectOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `IdentityCredential.token`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredential.token`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "token"))]
    pub fn token(&self) -> JsValue {
        match self.absent {}
    }

    /// `IdentityCredential.isAutoSelected`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredential.isAutoSelected`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isAutoSelected"))]
    pub fn is_auto_selected(
        &self,
        feature: crate::web::sys::features::IdentityCredentialIsAutoSelected,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `IdentityCredential.configURL`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredential.configURL`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "configURL"))]
    pub fn config_url(
        &self,
        feature: crate::web::sys::features::IdentityCredentialConfigUrl,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }
}

/// `IdentityCredentialError`: [MDN](https://developer.mozilla.org/docs/Web/API/IdentityCredentialError).
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredentialError`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IdentityCredentialError"))]
pub struct IdentityCredentialError {
    pub(in crate::web::sys) parent: DomException,
}

impl std::ops::Deref for IdentityCredentialError {
    type Target = DomException;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &DomException {
        &self.parent
    }
}

impl Clone for IdentityCredentialError {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdentityCredentialError {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdentityCredentialError {}

impl Handle for IdentityCredentialError {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdentityCredentialError {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IdentityCredentialError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdentityCredentialError {
    /// `new IdentityCredentialError(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredentialError.IdentityCredentialError`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "IdentityCredentialError"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::IdentityCredentialError,
    ) -> IdentityCredentialError {
        let _ = feature;
        match scope.absent {}
    }

    /// `new IdentityCredentialError(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredentialError.IdentityCredentialError`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "IdentityCredentialError"))]
    pub fn new_with_message(
        scope: &Window,
        feature: crate::web::sys::features::IdentityCredentialError,
        message: &str,
    ) -> IdentityCredentialError {
        let _ = (feature, message);
        match scope.absent {}
    }

    /// `new IdentityCredentialError(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredentialError.IdentityCredentialError`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "IdentityCredentialError"))]
    pub fn new_with_message_and_options(
        scope: &Window,
        feature: crate::web::sys::features::IdentityCredentialError,
        message: &str,
        options: &IdentityCredentialErrorInit,
    ) -> IdentityCredentialError {
        let _ = (feature, message, options);
        match scope.absent {}
    }

    /// `IdentityCredentialError.error`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredentialError.error`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "error"))]
    pub fn error(
        &self,
        feature: crate::web::sys::features::IdentityCredentialErrorError,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `IdentityCredentialError.url`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredentialError.url`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }
}
