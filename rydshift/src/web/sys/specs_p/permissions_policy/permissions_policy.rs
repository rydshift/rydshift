// What `permissions-policy` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PermissionsPolicy`: [MDN](https://developer.mozilla.org/docs/Web/API/PermissionsPolicy).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PermissionsPolicy`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PermissionsPolicy"))]
pub struct PermissionsPolicy {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PermissionsPolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PermissionsPolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PermissionsPolicy {}

impl Handle for PermissionsPolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PermissionsPolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PermissionsPolicy"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PermissionsPolicy {
    /// `PermissionsPolicy.allowsFeature`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PermissionsPolicy.allowsFeature`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "allowsFeature"))]
    pub fn allows_feature(&self, feature: &str) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `PermissionsPolicy.allowsFeature`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PermissionsPolicy.allowsFeature`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "allowsFeature"))]
    pub fn allows_feature_with_origin(&self, feature: &str, origin: &str) -> bool {
        let _ = (feature, origin);
        match self.absent {}
    }

    /// `PermissionsPolicy.features`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PermissionsPolicy.features`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "features"))]
    pub fn features(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `PermissionsPolicy.allowedFeatures`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PermissionsPolicy.allowedFeatures`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "allowedFeatures"))]
    pub fn allowed_features(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `PermissionsPolicy.getAllowlistForFeature`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PermissionsPolicy.getAllowlistForFeature`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllowlistForFeature"))]
    pub fn get_allowlist_for_feature(&self, feature: &str) -> Vec<String> {
        let _ = feature;
        match self.absent {}
    }
}
