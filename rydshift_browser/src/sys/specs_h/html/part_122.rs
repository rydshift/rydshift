// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CustomElementRegistry {
    /// `new CustomElementRegistry(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CustomElementRegistry.CustomElementRegistry`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "CustomElementRegistry"))]
    pub fn new(scope: &Window) -> CustomElementRegistry {
        match scope.absent {}
    }

    /// `CustomElementRegistry.define`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "define", throws))]
    pub fn define(
        &self,
        name: &str,
        constructor: &JsValue,
    ) -> Result<(), CustomElementRegistryDefineError> {
        let _ = (name, constructor);
        match self.absent {}
    }

    /// `CustomElementRegistry.define`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "define", throws))]
    pub fn define_with_options(
        &self,
        name: &str,
        constructor: &JsValue,
        options: &ElementDefinitionOptions,
    ) -> Result<(), CustomElementRegistryDefineError> {
        let _ = (name, constructor, options);
        match self.absent {}
    }

    /// `CustomElementRegistry.get`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CustomElementRegistry.get`).
    #[cfg_attr(rydshift, rydshift::host(method = "get"))]
    pub fn get(&self, feature: crate::features::CustomElementRegistryGet, name: &str) -> JsValue {
        let _ = (feature, name);
        match self.absent {}
    }

    /// `CustomElementRegistry.getName`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CustomElementRegistry.getName`).
    #[cfg_attr(rydshift, rydshift::host(method = "getName"))]
    pub fn get_name(
        &self,
        feature: crate::features::CustomElementRegistryGetName,
        constructor: &JsValue,
    ) -> Option<String> {
        let _ = (feature, constructor);
        match self.absent {}
    }

    /// `CustomElementRegistry.whenDefined`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "whenDefined", throws, promise))]
    pub fn when_defined(&self, name: &str) -> Promised<Result<JsValue, JsError>> {
        let _ = name;
        match self.absent {}
    }

    /// `CustomElementRegistry.upgrade`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "upgrade"))]
    pub fn upgrade(&self, root: &Node) {
        let _ = root;
        match self.absent {}
    }

    /// `CustomElementRegistry.initialize`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CustomElementRegistry.initialize`).
    #[cfg_attr(rydshift, rydshift::host(method = "initialize", throws))]
    pub fn initialize(
        &self,
        feature: crate::features::CustomElementRegistryInitialize,
        root: &Node,
    ) -> Result<(), NotSupportedError> {
        let _ = (feature, root);
        match self.absent {}
    }
}

/// `ElementInternals`: [MDN](https://developer.mozilla.org/docs/Web/API/ElementInternals).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "ElementInternals"))]
pub struct ElementInternals {
    pub(in crate::sys) absent: Absent,
}

impl Clone for ElementInternals {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ElementInternals {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ElementInternals {}

impl Handle for ElementInternals {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ElementInternals {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ElementInternals"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
