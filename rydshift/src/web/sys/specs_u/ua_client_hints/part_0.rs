// What `ua-client-hints` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.userAgentData`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.userAgentData`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "userAgentData"))]
    pub fn user_agent_data(
        &self,
        feature: crate::web::sys::features::NavigatorUserAgentData,
    ) -> NavigatorUaData {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.userAgentData`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.userAgentData`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "userAgentData"))]
    pub fn user_agent_data(
        &self,
        feature: crate::web::sys::features::WorkerNavigatorUserAgentData,
    ) -> NavigatorUaData {
        let _ = feature;
        match self.absent {}
    }
}

/// `NavigatorUAData`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigatorUAData).
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NavigatorUAData"))]
pub struct NavigatorUaData {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NavigatorUaData {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigatorUaData {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigatorUaData {}

impl Handle for NavigatorUaData {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigatorUaData {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NavigatorUAData"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NavigatorUaData {
    /// `NavigatorUAData.brands`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.brands`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "brands"))]
    pub fn brands(&self) -> Vec<NavigatorUaBrandVersion> {
        match self.absent {}
    }

    /// `NavigatorUAData.mobile`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.mobile`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mobile"))]
    pub fn mobile(&self) -> bool {
        match self.absent {}
    }

    /// `NavigatorUAData.platform`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.platform`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "platform"))]
    pub fn platform(&self, feature: crate::web::sys::features::NavigatorUaDataPlatform) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `NavigatorUAData.getHighEntropyValues`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.getHighEntropyValues`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getHighEntropyValues", throws, promise)
    )]
    pub fn get_high_entropy_values(
        &self,
        hints: &[&str],
    ) -> Promised<Result<UaDataValues, JsError>> {
        let _ = hints;
        match self.absent {}
    }

    /// `NavigatorUAData.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(
        &self,
        feature: crate::web::sys::features::NavigatorUaDataToJson,
    ) -> UaLowEntropyJson {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `NavigatorUABrandVersion`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NavigatorUaBrandVersion {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "brand"))]
    pub brand: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "version"))]
    pub version: Option<String>,
}

/// The dictionary `UADataValues`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct UaDataValues {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "architecture"))]
    pub architecture: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bitness"))]
    pub bitness: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "brands"))]
    pub brands: Option<Vec<NavigatorUaBrandVersion>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "formFactors"))]
    pub form_factors: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fullVersionList"))]
    pub full_version_list: Option<Vec<NavigatorUaBrandVersion>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "model"))]
    pub model: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mobile"))]
    pub mobile: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "platform"))]
    pub platform: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "platformVersion"))]
    pub platform_version: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "uaFullVersion"))]
    pub ua_full_version: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "wow64"))]
    pub wow_64: Option<bool>,
}

/// The dictionary `UALowEntropyJSON`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct UaLowEntropyJson {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "brands"))]
    pub brands: Option<Vec<NavigatorUaBrandVersion>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mobile"))]
    pub mobile: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "platform"))]
    pub platform: Option<String>,
}
