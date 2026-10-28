// What `background-fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `BackgroundFetchManager`: [MDN](https://developer.mozilla.org/docs/Web/API/BackgroundFetchManager).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchManager`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BackgroundFetchManager"))]
pub struct BackgroundFetchManager {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for BackgroundFetchManager {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BackgroundFetchManager {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BackgroundFetchManager {}

impl Handle for BackgroundFetchManager {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BackgroundFetchManager {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BackgroundFetchManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BackgroundFetchManager {
    /// `BackgroundFetchManager.fetch`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchManager.fetch`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fetch", throws, promise))]
    pub fn fetch(
        &self,
        id: &str,
        requests: RequestOrStringOrRequestInfoSequence,
    ) -> Promised<Result<BackgroundFetchRegistration, JsError>> {
        let _ = (id, requests);
        match self.absent {}
    }

    /// `BackgroundFetchManager.fetch`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchManager.fetch`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fetch", throws, promise))]
    pub fn fetch_with_options(
        &self,
        id: &str,
        requests: RequestOrStringOrRequestInfoSequence,
        options: &BackgroundFetchOptions,
    ) -> Promised<Result<BackgroundFetchRegistration, JsError>> {
        let _ = (id, requests, options);
        match self.absent {}
    }

    /// `BackgroundFetchManager.get`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchManager.get`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", promise))]
    pub fn get(&self, id: &str) -> Promised<Option<BackgroundFetchRegistration>> {
        let _ = id;
        match self.absent {}
    }

    /// `BackgroundFetchManager.getIds`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchManager.getIds`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getIds", promise))]
    pub fn get_ids(&self) -> Promised<Vec<String>> {
        match self.absent {}
    }
}

/// `BackgroundFetchRegistration`: [MDN](https://developer.mozilla.org/docs/Web/API/BackgroundFetchRegistration).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "BackgroundFetchRegistration")
)]
pub struct BackgroundFetchRegistration {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for BackgroundFetchRegistration {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for BackgroundFetchRegistration {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BackgroundFetchRegistration {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BackgroundFetchRegistration {}

impl Handle for BackgroundFetchRegistration {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BackgroundFetchRegistration {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "BackgroundFetchRegistration")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
