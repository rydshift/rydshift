// What `trusted-types` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TrustedTypePolicyFactory`: [MDN](https://developer.mozilla.org/docs/Web/API/TrustedTypePolicyFactory).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TrustedTypePolicyFactory"))]
pub struct TrustedTypePolicyFactory {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TrustedTypePolicyFactory {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TrustedTypePolicyFactory {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TrustedTypePolicyFactory {}

impl Handle for TrustedTypePolicyFactory {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TrustedTypePolicyFactory {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TrustedTypePolicyFactory"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TrustedTypePolicyFactory {
    /// `TrustedTypePolicyFactory.createPolicy`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.createPolicy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createPolicy"))]
    pub fn create_policy(&self, policy_name: &str) -> TrustedTypePolicy {
        let _ = policy_name;
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.createPolicy`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.createPolicy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createPolicy"))]
    pub fn create_policy_with_policy_options(
        &self,
        policy_name: &str,
        policy_options: &TrustedTypePolicyOptions,
    ) -> TrustedTypePolicy {
        let _ = (policy_name, policy_options);
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.isHTML`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.isHTML`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isHTML"))]
    pub fn is_html(&self, value: &JsValue) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.isScript`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.isScript`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isScript"))]
    pub fn is_script(&self, value: &JsValue) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.isScriptURL`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.isScriptURL`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isScriptURL"))]
    pub fn is_script_url(&self, value: &JsValue) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.emptyHTML`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.emptyHTML`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "emptyHTML"))]
    pub fn empty_html(&self) -> TrustedHtml {
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.emptyScript`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.emptyScript`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "emptyScript"))]
    pub fn empty_script(&self) -> TrustedScript {
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.getAttributeType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.getAttributeType`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttributeType"))]
    pub fn get_attribute_type(&self, tag_name: &str, attribute: &str) -> Option<String> {
        let _ = (tag_name, attribute);
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.getAttributeType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.getAttributeType`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttributeType"))]
    pub fn get_attribute_type_with_element_ns(
        &self,
        tag_name: &str,
        attribute: &str,
        element_ns: Option<&str>,
    ) -> Option<String> {
        let _ = (tag_name, attribute, element_ns);
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.getAttributeType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.getAttributeType`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttributeType"))]
    pub fn get_attribute_type_with_element_ns_and_attr_ns(
        &self,
        tag_name: &str,
        attribute: &str,
        element_ns: Option<&str>,
        attr_ns: Option<&str>,
    ) -> Option<String> {
        let _ = (tag_name, attribute, element_ns, attr_ns);
        match self.absent {}
    }
}

impl TrustedTypePolicyFactory {
    /// `TrustedTypePolicyFactory.getPropertyType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.getPropertyType`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPropertyType"))]
    pub fn get_property_type(&self, tag_name: &str, property: &str) -> Option<String> {
        let _ = (tag_name, property);
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.getPropertyType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.getPropertyType`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPropertyType"))]
    pub fn get_property_type_with_element_ns(
        &self,
        tag_name: &str,
        property: &str,
        element_ns: Option<&str>,
    ) -> Option<String> {
        let _ = (tag_name, property, element_ns);
        match self.absent {}
    }

    /// `TrustedTypePolicyFactory.defaultPolicy`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory.defaultPolicy`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "defaultPolicy"))]
    pub fn default_policy(&self) -> Option<TrustedTypePolicy> {
        match self.absent {}
    }
}
