// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl BeforeUnloadEvent {
    /// `BeforeUnloadEvent.returnValue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.BeforeUnloadEvent.returnValue`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "returnValue"))]
    pub fn return_value(
        &self,
        feature: crate::web::sys::features::BeforeUnloadEventReturnValue,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `BeforeUnloadEvent.returnValue`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.BeforeUnloadEvent.returnValue`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "returnValue"))]
    pub fn set_return_value(
        &self,
        feature: crate::web::sys::features::BeforeUnloadEventReturnValue,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `NotRestoredReasonDetails`: [MDN](https://developer.mozilla.org/docs/Web/API/NotRestoredReasonDetails).
/// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasonDetails`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NotRestoredReasonDetails"))]
pub struct NotRestoredReasonDetails {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NotRestoredReasonDetails {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NotRestoredReasonDetails {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NotRestoredReasonDetails {}

impl Handle for NotRestoredReasonDetails {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NotRestoredReasonDetails {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NotRestoredReasonDetails"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NotRestoredReasonDetails {
    /// `NotRestoredReasonDetails.reason`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasonDetails.reason`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "reason"))]
    pub fn reason(&self) -> String {
        match self.absent {}
    }

    /// `NotRestoredReasonDetails.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasonDetails.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `NotRestoredReasons`: [MDN](https://developer.mozilla.org/docs/Web/API/NotRestoredReasons).
/// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NotRestoredReasons"))]
pub struct NotRestoredReasons {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NotRestoredReasons {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NotRestoredReasons {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NotRestoredReasons {}

impl Handle for NotRestoredReasons {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NotRestoredReasons {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NotRestoredReasons"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NotRestoredReasons {
    /// `NotRestoredReasons.src`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons.src`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "src"))]
    pub fn src(&self) -> Option<String> {
        match self.absent {}
    }

    /// `NotRestoredReasons.id`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> Option<String> {
        match self.absent {}
    }

    /// `NotRestoredReasons.name`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `NotRestoredReasons.url`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons.url`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> Option<String> {
        match self.absent {}
    }

    /// `NotRestoredReasons.reasons`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons.reasons`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "reasons"))]
    pub fn reasons(&self) -> Option<Vec<NotRestoredReasonDetails>> {
        match self.absent {}
    }

    /// `NotRestoredReasons.children`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons.children`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "children"))]
    pub fn children(&self) -> Option<Vec<NotRestoredReasons>> {
        match self.absent {}
    }

    /// `NotRestoredReasons.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}
