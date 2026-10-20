// What `encrypted-media` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlMediaElement {
    /// `HTMLMediaElement.mediaKeys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mediaKeys"))]
    pub fn media_keys(&self) -> Option<MediaKeys> {
        match self.absent {}
    }

    /// `HTMLMediaElement.onencrypted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onencrypted"))]
    pub fn onencrypted(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLMediaElement.onencrypted`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onencrypted"))]
    pub fn set_onencrypted(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.onwaitingforkey`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.waitingforkey_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onwaitingforkey"))]
    pub fn onwaitingforkey(
        &self,
        feature: crate::features::HtmlMediaElementOnwaitingforkey,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMediaElement.onwaitingforkey`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.waitingforkey_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onwaitingforkey"))]
    pub fn set_onwaitingforkey(
        &self,
        feature: crate::features::HtmlMediaElementOnwaitingforkey,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMediaElement.setMediaKeys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setMediaKeys", throws, promise))]
    pub fn set_media_keys(&self, media_keys: Option<&MediaKeys>) -> Promised<Result<(), JsError>> {
        let _ = media_keys;
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.requestMediaKeySystemAccess`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestMediaKeySystemAccess", throws, promise)
    )]
    pub fn request_media_key_system_access(
        &self,
        key_system: &str,
        supported_configurations: &[MediaKeySystemConfiguration],
    ) -> Promised<Result<MediaKeySystemAccess, JsError>> {
        let _ = (key_system, supported_configurations);
        match self.absent {}
    }
}

/// The dictionary `MediaKeySystemConfiguration`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaKeySystemConfiguration {
    #[cfg_attr(rydshift, rydshift::host(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "initDataTypes"))]
    pub init_data_types: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "audioCapabilities"))]
    pub audio_capabilities: Option<Vec<MediaKeySystemMediaCapability>>,
    #[cfg_attr(rydshift, rydshift::host(member = "videoCapabilities"))]
    pub video_capabilities: Option<Vec<MediaKeySystemMediaCapability>>,
    #[cfg_attr(rydshift, rydshift::host(member = "distinctiveIdentifier"))]
    pub distinctive_identifier: Option<MediaKeysRequirement>,
    #[cfg_attr(rydshift, rydshift::host(member = "persistentState"))]
    pub persistent_state: Option<MediaKeysRequirement>,
    #[cfg_attr(rydshift, rydshift::host(member = "sessionTypes"))]
    pub session_types: Option<Vec<String>>,
}

/// The enumeration `MediaKeySessionType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaKeySessionType {
    #[cfg_attr(rydshift, rydshift::host(value = "temporary"))]
    Temporary,
    #[cfg_attr(rydshift, rydshift::host(value = "persistent-license"))]
    PersistentLicense,
}

/// The enumeration `MediaKeyStatus`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaKeyStatus {
    #[cfg_attr(rydshift, rydshift::host(value = "usable"))]
    Usable,
    #[cfg_attr(rydshift, rydshift::host(value = "expired"))]
    Expired,
    #[cfg_attr(rydshift, rydshift::host(value = "released"))]
    Released,
    #[cfg_attr(rydshift, rydshift::host(value = "output-restricted"))]
    OutputRestricted,
    #[cfg_attr(rydshift, rydshift::host(value = "output-downscaled"))]
    OutputDownscaled,
    #[cfg_attr(rydshift, rydshift::host(value = "usable-in-future"))]
    UsableInFuture,
    #[cfg_attr(rydshift, rydshift::host(value = "status-pending"))]
    StatusPending,
    #[cfg_attr(rydshift, rydshift::host(value = "internal-error"))]
    InternalError,
}

/// The dictionary `MediaKeysPolicy`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaKeysPolicy {
    #[cfg_attr(rydshift, rydshift::host(member = "minHdcpVersion"))]
    pub min_hdcp_version: Option<String>,
}

/// The enumeration `MediaKeySessionClosedReason`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaKeySessionClosedReason {
    #[cfg_attr(rydshift, rydshift::host(value = "internal-error"))]
    InternalError,
    #[cfg_attr(rydshift, rydshift::host(value = "closed-by-application"))]
    ClosedByApplication,
    #[cfg_attr(rydshift, rydshift::host(value = "release-acknowledged"))]
    ReleaseAcknowledged,
    #[cfg_attr(rydshift, rydshift::host(value = "hardware-context-reset"))]
    HardwareContextReset,
    #[cfg_attr(rydshift, rydshift::host(value = "resource-evicted"))]
    ResourceEvicted,
}

/// The dictionary `MediaKeyMessageEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct MediaKeyMessageEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "messageType"))]
    pub message_type: MediaKeyMessageType,
    #[cfg_attr(rydshift, rydshift::host(member = "message"))]
    pub message: JsValue,
}

/// The enumeration `MediaKeyMessageType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaKeyMessageType {
    #[cfg_attr(rydshift, rydshift::host(value = "license-request"))]
    LicenseRequest,
    #[cfg_attr(rydshift, rydshift::host(value = "license-renewal"))]
    LicenseRenewal,
    #[cfg_attr(rydshift, rydshift::host(value = "license-release"))]
    LicenseRelease,
    #[cfg_attr(rydshift, rydshift::host(value = "individualization-request"))]
    IndividualizationRequest,
}

/// The dictionary `MediaEncryptedEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaEncryptedEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "initDataType"))]
    pub init_data_type: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "initData"))]
    pub init_data: Option<JsValue>,
}
