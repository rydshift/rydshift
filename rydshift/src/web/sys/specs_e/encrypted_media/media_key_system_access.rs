// What `encrypted-media` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaKeySystemAccess`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaKeySystemAccess).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaKeySystemAccess"))]
pub struct MediaKeySystemAccess {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MediaKeySystemAccess {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaKeySystemAccess {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaKeySystemAccess {}

impl Handle for MediaKeySystemAccess {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaKeySystemAccess {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaKeySystemAccess"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaKeySystemAccess {
    /// `MediaKeySystemAccess.keySystem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "keySystem"))]
    pub fn key_system(&self) -> String {
        match self.absent {}
    }

    /// `MediaKeySystemAccess.getConfiguration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getConfiguration"))]
    pub fn get_configuration(&self) -> MediaKeySystemConfiguration {
        match self.absent {}
    }

    /// `MediaKeySystemAccess.createMediaKeys`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createMediaKeys", throws, promise)
    )]
    pub fn create_media_keys(&self) -> Promised<Result<MediaKeys, JsError>> {
        match self.absent {}
    }
}

/// `MediaKeys`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaKeys).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaKeys"))]
pub struct MediaKeys {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MediaKeys {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaKeys {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaKeys {}

impl Handle for MediaKeys {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaKeys {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaKeys"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaKeys {
    /// `MediaKeys.createSession`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSession", throws))]
    pub fn create_session(&self) -> Result<MediaKeySession, JsError> {
        match self.absent {}
    }

    /// `MediaKeys.createSession`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSession", throws))]
    pub fn create_session_with_session_type(
        &self,
        session_type: MediaKeySessionType,
    ) -> Result<MediaKeySession, JsError> {
        let _ = session_type;
        match self.absent {}
    }

    /// `MediaKeys.getStatusForPolicy`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MediaKeys.getStatusForPolicy`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getStatusForPolicy", throws, promise)
    )]
    pub fn get_status_for_policy(
        &self,
        feature: crate::web::sys::features::MediaKeysGetStatusForPolicy,
    ) -> Promised<Result<MediaKeyStatus, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaKeys.getStatusForPolicy`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MediaKeys.getStatusForPolicy`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getStatusForPolicy", throws, promise)
    )]
    pub fn get_status_for_policy_with_policy(
        &self,
        feature: crate::web::sys::features::MediaKeysGetStatusForPolicy,
        policy: &MediaKeysPolicy,
    ) -> Promised<Result<MediaKeyStatus, JsError>> {
        let _ = (feature, policy);
        match self.absent {}
    }

    /// `MediaKeys.setServerCertificate`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setServerCertificate", throws, promise)
    )]
    pub fn set_server_certificate(
        &self,
        server_certificate: &[u8],
    ) -> Promised<Result<bool, JsError>> {
        let _ = server_certificate;
        match self.absent {}
    }
}

/// `MediaKeySession`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaKeySession).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaKeySession"))]
pub struct MediaKeySession {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for MediaKeySession {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for MediaKeySession {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaKeySession {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaKeySession {}

impl Handle for MediaKeySession {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaKeySession {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaKeySession"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
