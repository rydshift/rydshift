// What `background-fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl BackgroundFetchRegistration {
    /// `BackgroundFetchRegistration.id`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.uploadTotal`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.uploadTotal`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "uploadTotal"))]
    pub fn upload_total(&self) -> u64 {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.uploaded`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.uploaded`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "uploaded"))]
    pub fn uploaded(&self) -> u64 {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.downloadTotal`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.downloadTotal`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "downloadTotal"))]
    pub fn download_total(&self) -> u64 {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.downloaded`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.downloaded`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "downloaded"))]
    pub fn downloaded(&self) -> u64 {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.result`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.result`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> BackgroundFetchResult {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.failureReason`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.failureReason`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "failureReason"))]
    pub fn failure_reason(&self) -> BackgroundFetchFailureReason {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.recordsAvailable`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.recordsAvailable`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "recordsAvailable"))]
    pub fn records_available(&self) -> bool {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.onprogress`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.progress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onprogress"))]
    pub fn onprogress(&self) -> JsValue {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.onprogress`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.progress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onprogress"))]
    pub fn set_onprogress(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl BackgroundFetchRegistration {
    /// `BackgroundFetchRegistration.abort`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.abort`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "abort", promise))]
    pub fn abort(&self) -> Promised<bool> {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.match`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.match`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "match", throws, promise))]
    pub fn match_(&self, request: RequestInfo) -> Promised<Result<BackgroundFetchRecord, JsError>> {
        let _ = request;
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.match`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.match`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "match", throws, promise))]
    pub fn match_with_options(
        &self,
        request: RequestInfo,
        options: &CacheQueryOptions,
    ) -> Promised<Result<BackgroundFetchRecord, JsError>> {
        let _ = (request, options);
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.matchAll`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.matchAll`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matchAll", throws, promise))]
    pub fn match_all(&self) -> Promised<Result<Vec<BackgroundFetchRecord>, JsError>> {
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.matchAll`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.matchAll`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matchAll", throws, promise))]
    pub fn match_all_with_request(
        &self,
        request: RequestInfo,
    ) -> Promised<Result<Vec<BackgroundFetchRecord>, JsError>> {
        let _ = request;
        match self.absent {}
    }

    /// `BackgroundFetchRegistration.matchAll`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration.matchAll`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matchAll", throws, promise))]
    pub fn match_all_with_request_and_options(
        &self,
        request: RequestInfo,
        options: &CacheQueryOptions,
    ) -> Promised<Result<Vec<BackgroundFetchRecord>, JsError>> {
        let _ = (request, options);
        match self.absent {}
    }
}

/// `BackgroundFetchRecord`: [MDN](https://developer.mozilla.org/docs/Web/API/BackgroundFetchRecord).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRecord`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BackgroundFetchRecord"))]
pub struct BackgroundFetchRecord {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for BackgroundFetchRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BackgroundFetchRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BackgroundFetchRecord {}

impl Handle for BackgroundFetchRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BackgroundFetchRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BackgroundFetchRecord"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
