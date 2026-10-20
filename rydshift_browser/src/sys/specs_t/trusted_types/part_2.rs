// What `trusted-types` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TrustedTypePolicy {
    /// `TrustedTypePolicy.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy.name`).
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `TrustedTypePolicy.createHTML`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy.createHTML`).
    #[cfg_attr(rydshift, rydshift::host(method = "createHTML", variadic))]
    pub fn create_html(&self, input: &str, arguments: &[JsValue]) -> TrustedHtml {
        let _ = (input, arguments);
        match self.absent {}
    }

    /// `TrustedTypePolicy.createScript`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy.createScript`).
    #[cfg_attr(rydshift, rydshift::host(method = "createScript", variadic))]
    pub fn create_script(&self, input: &str, arguments: &[JsValue]) -> TrustedScript {
        let _ = (input, arguments);
        match self.absent {}
    }

    /// `TrustedTypePolicy.createScriptURL`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy.createScriptURL`).
    #[cfg_attr(rydshift, rydshift::host(method = "createScriptURL", variadic))]
    pub fn create_script_url(&self, input: &str, arguments: &[JsValue]) -> TrustedScriptUrl {
        let _ = (input, arguments);
        match self.absent {}
    }
}

impl Window {
    /// `Window.trustedTypes`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
    #[cfg_attr(rydshift, rydshift::host(getter = "trustedTypes"))]
    pub fn trusted_types(
        &self,
        feature: crate::features::WindowTrustedTypes,
    ) -> TrustedTypePolicyFactory {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.trustedTypes`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
    #[cfg_attr(rydshift, rydshift::host(getter = "trustedTypes"))]
    pub fn trusted_types(
        &self,
        feature: crate::features::WorkerGlobalScopeTrustedTypes,
    ) -> TrustedTypePolicyFactory {
        let _ = feature;
        match self.absent {}
    }
}

impl Global {
    /// `Global.trustedTypes`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
    #[cfg_attr(rydshift, rydshift::host(getter = "trustedTypes"))]
    pub fn trusted_types(
        &self,
        feature: crate::features::GlobalTrustedTypes,
    ) -> TrustedTypePolicyFactory {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `TrustedTypePolicyOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct TrustedTypePolicyOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "createHTML"))]
    pub create_html: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift::host(member = "createScript"))]
    pub create_script: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift::host(member = "createScriptURL"))]
    pub create_script_url: Option<JsFunction>,
}
