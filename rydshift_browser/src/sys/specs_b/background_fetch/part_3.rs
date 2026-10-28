// What `background-fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.onbackgroundfetchsuccess`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchsuccess_event`).
    #[cfg_attr(rydshift, rydshift::web(getter = "onbackgroundfetchsuccess"))]
    pub fn onbackgroundfetchsuccess(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnbackgroundfetchsuccess,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onbackgroundfetchsuccess`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchsuccess_event`).
    #[cfg_attr(rydshift, rydshift::web(setter = "onbackgroundfetchsuccess"))]
    pub fn set_onbackgroundfetchsuccess(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnbackgroundfetchsuccess,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onbackgroundfetchfail`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchfail_event`).
    #[cfg_attr(rydshift, rydshift::web(getter = "onbackgroundfetchfail"))]
    pub fn onbackgroundfetchfail(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnbackgroundfetchfail,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onbackgroundfetchfail`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchfail_event`).
    #[cfg_attr(rydshift, rydshift::web(setter = "onbackgroundfetchfail"))]
    pub fn set_onbackgroundfetchfail(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnbackgroundfetchfail,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onbackgroundfetchabort`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchabort_event`).
    #[cfg_attr(rydshift, rydshift::web(getter = "onbackgroundfetchabort"))]
    pub fn onbackgroundfetchabort(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnbackgroundfetchabort,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onbackgroundfetchabort`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchabort_event`).
    #[cfg_attr(rydshift, rydshift::web(setter = "onbackgroundfetchabort"))]
    pub fn set_onbackgroundfetchabort(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnbackgroundfetchabort,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onbackgroundfetchclick`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchclick_event`).
    #[cfg_attr(rydshift, rydshift::web(getter = "onbackgroundfetchclick"))]
    pub fn onbackgroundfetchclick(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnbackgroundfetchclick,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onbackgroundfetchclick`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchclick_event`).
    #[cfg_attr(rydshift, rydshift::web(setter = "onbackgroundfetchclick"))]
    pub fn set_onbackgroundfetchclick(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnbackgroundfetchclick,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `BackgroundFetchOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct BackgroundFetchOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "icons"))]
    pub icons: Option<Vec<ImageResource>>,
    #[cfg_attr(rydshift, rydshift::web(member = "title"))]
    pub title: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "downloadTotal"))]
    pub download_total: Option<u64>,
}

/// The enumeration `BackgroundFetchResult`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BackgroundFetchResult {
    #[cfg_attr(rydshift, rydshift::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift::web(value = "success"))]
    Success,
    #[cfg_attr(rydshift, rydshift::web(value = "failure"))]
    Failure,
}

/// The enumeration `BackgroundFetchFailureReason`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BackgroundFetchFailureReason {
    #[cfg_attr(rydshift, rydshift::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift::web(value = "aborted"))]
    Aborted,
    #[cfg_attr(rydshift, rydshift::web(value = "bad-status"))]
    BadStatus,
    #[cfg_attr(rydshift, rydshift::web(value = "fetch-error"))]
    FetchError,
    #[cfg_attr(rydshift, rydshift::web(value = "quota-exceeded"))]
    QuotaExceeded,
    #[cfg_attr(rydshift, rydshift::web(value = "download-total-exceeded"))]
    DownloadTotalExceeded,
}

/// The dictionary `BackgroundFetchEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct BackgroundFetchEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "registration"))]
    pub registration: BackgroundFetchRegistration,
}

/// The dictionary `BackgroundFetchUIOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct BackgroundFetchUiOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "icons"))]
    pub icons: Option<Vec<ImageResource>>,
    #[cfg_attr(rydshift, rydshift::web(member = "title"))]
    pub title: Option<String>,
}
