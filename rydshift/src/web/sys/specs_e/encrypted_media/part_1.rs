// What `encrypted-media` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MediaKeySession {
    /// `MediaKeySession.sessionId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sessionId"))]
    pub fn session_id(&self) -> String {
        match self.absent {}
    }

    /// `MediaKeySession.expiration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "expiration"))]
    pub fn expiration(&self) -> f64 {
        match self.absent {}
    }

    /// `MediaKeySession.closed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "closed", throws, promise))]
    pub fn closed(&self) -> Promised<Result<MediaKeySessionClosedReason, JsError>> {
        match self.absent {}
    }

    /// `MediaKeySession.keyStatuses`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "keyStatuses"))]
    pub fn key_statuses(&self) -> MediaKeyStatusMap {
        match self.absent {}
    }

    /// `MediaKeySession.onkeystatuseschange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeystatuseschange"))]
    pub fn onkeystatuseschange(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaKeySession.onkeystatuseschange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeystatuseschange"))]
    pub fn set_onkeystatuseschange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaKeySession.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaKeySession.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaKeySession.generateRequest`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "generateRequest", throws, promise)
    )]
    pub fn generate_request(
        &self,
        init_data_type: &str,
        init_data: &[u8],
    ) -> Promised<Result<(), JsError>> {
        let _ = (init_data_type, init_data);
        match self.absent {}
    }

    /// `MediaKeySession.load`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "load", throws, promise))]
    pub fn load(&self, session_id: &str) -> Promised<Result<bool, JsError>> {
        let _ = session_id;
        match self.absent {}
    }
}

impl MediaKeySession {
    /// `MediaKeySession.update`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "update", throws, promise))]
    pub fn update(&self, response: &[u8]) -> Promised<Result<(), JsError>> {
        let _ = response;
        match self.absent {}
    }

    /// `MediaKeySession.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws, promise))]
    pub fn close(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `MediaKeySession.remove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "remove", throws, promise))]
    pub fn remove(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }
}

/// `MediaKeyStatusMap`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaKeyStatusMap).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaKeyStatusMap"))]
pub struct MediaKeyStatusMap {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MediaKeyStatusMap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaKeyStatusMap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaKeyStatusMap {}

impl Handle for MediaKeyStatusMap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaKeyStatusMap {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaKeyStatusMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaKeyStatusMap {
    /// `MediaKeyStatusMap.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys"))]
    pub fn keys(&self) -> Vec<Vec<u8>> {
        match self.absent {}
    }

    /// `MediaKeyStatusMap.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<MediaKeyStatus> {
        match self.absent {}
    }

    /// `MediaKeyStatusMap.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `MediaKeyStatusMap.has`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, key_id: &[u8]) -> bool {
        let _ = key_id;
        match self.absent {}
    }

    /// `MediaKeyStatusMap.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws))]
    pub fn get(&self, key_id: &[u8]) -> Result<Option<MediaKeyStatus>, JsError> {
        let _ = key_id;
        match self.absent {}
    }
}
