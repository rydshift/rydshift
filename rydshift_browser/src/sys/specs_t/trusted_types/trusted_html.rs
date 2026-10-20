// What `trusted-types` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TrustedHTML`: [MDN](https://developer.mozilla.org/docs/Web/API/TrustedHTML).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedHTML`).
#[cfg_attr(rydshift, rydshift::host(interface = "TrustedHTML"))]
pub struct TrustedHtml {
    pub(in crate::sys) absent: Absent,
}

impl Clone for TrustedHtml {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TrustedHtml {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TrustedHtml {}

impl Handle for TrustedHtml {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TrustedHtml {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedHTML"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TrustedHtml {
    /// `TrustedHTML.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedHTML.toJSON`).
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self, feature: crate::features::TrustedHtmlToJson) -> String {
        let _ = feature;
        match self.absent {}
    }
}

/// `TrustedScript`: [MDN](https://developer.mozilla.org/docs/Web/API/TrustedScript).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScript`).
#[cfg_attr(rydshift, rydshift::host(interface = "TrustedScript"))]
pub struct TrustedScript {
    pub(in crate::sys) absent: Absent,
}

impl Clone for TrustedScript {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TrustedScript {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TrustedScript {}

impl Handle for TrustedScript {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TrustedScript {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedScript"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TrustedScript {
    /// `TrustedScript.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScript.toJSON`).
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self, feature: crate::features::TrustedScriptToJson) -> String {
        let _ = feature;
        match self.absent {}
    }
}

/// `TrustedScriptURL`: [MDN](https://developer.mozilla.org/docs/Web/API/TrustedScriptURL).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScriptURL`).
#[cfg_attr(rydshift, rydshift::host(interface = "TrustedScriptURL"))]
pub struct TrustedScriptUrl {
    pub(in crate::sys) absent: Absent,
}

impl Clone for TrustedScriptUrl {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TrustedScriptUrl {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TrustedScriptUrl {}

impl Handle for TrustedScriptUrl {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TrustedScriptUrl {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedScriptURL"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TrustedScriptUrl {
    /// `TrustedScriptURL.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScriptURL.toJSON`).
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self, feature: crate::features::TrustedScriptUrlToJson) -> String {
        let _ = feature;
        match self.absent {}
    }
}

/// `TrustedTypePolicyFactory`: [MDN](https://developer.mozilla.org/docs/Web/API/TrustedTypePolicyFactory).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory`).
#[cfg_attr(rydshift, rydshift::host(interface = "TrustedTypePolicyFactory"))]
pub struct TrustedTypePolicyFactory {
    pub(in crate::sys) absent: Absent,
}

impl Clone for TrustedTypePolicyFactory {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TrustedTypePolicyFactory {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TrustedTypePolicyFactory {}

impl Handle for TrustedTypePolicyFactory {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TrustedTypePolicyFactory {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedTypePolicyFactory"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
