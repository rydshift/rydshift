// What `trusted-types` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TrustedTypePolicy`: [MDN](https://developer.mozilla.org/docs/Web/API/TrustedTypePolicy).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TrustedTypePolicy"))]
pub struct TrustedTypePolicy {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TrustedTypePolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TrustedTypePolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TrustedTypePolicy {}

impl Handle for TrustedTypePolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TrustedTypePolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TrustedTypePolicy"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TrustedTypePolicy {
    /// `TrustedTypePolicy.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `TrustedTypePolicy.createHTML`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy.createHTML`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createHTML", variadic))]
    pub fn create_html(&self, input: &str, arguments: &[JsValue]) -> TrustedHtml {
        let _ = (input, arguments);
        match self.absent {}
    }

    /// `TrustedTypePolicy.createScript`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy.createScript`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createScript", variadic))]
    pub fn create_script(&self, input: &str, arguments: &[JsValue]) -> TrustedScript {
        let _ = (input, arguments);
        match self.absent {}
    }

    /// `TrustedTypePolicy.createScriptURL`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy.createScriptURL`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createScriptURL", variadic))]
    pub fn create_script_url(&self, input: &str, arguments: &[JsValue]) -> TrustedScriptUrl {
        let _ = (input, arguments);
        match self.absent {}
    }
}

impl Global {
    /// `Global.trustedTypes`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "trustedTypes"))]
    pub fn trusted_types(
        &self,
        feature: crate::web::sys::features::GlobalTrustedTypes,
    ) -> TrustedTypePolicyFactory {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `TrustedTypePolicyOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TrustedTypePolicyOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "createHTML"))]
    pub create_html: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "createScript"))]
    pub create_script: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "createScriptURL"))]
    pub create_script_url: Option<JsFunction>,
}
