// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope takes `ShareData.text`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.share.data_text_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShareDataText {
    _detected: (),
}

impl ShareDataText {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"share"}},"leading":[],"route":[{"member":"text","before":[["files","Undefined"]]}],"value":null,"trailing":0},{"call":{"Method":{"member":"canShare"}},"leading":[],"route":[{"member":"text","before":[["files","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::Navigator) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `MediaDecodingConfiguration.keySystemConfiguration`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MediaCapabilities.decodingInfo.configuration_parameter.keySystemConfiguration`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaDecodingConfigurationKeySystemConfiguration {
    _detected: (),
}

impl MediaDecodingConfigurationKeySystemConfiguration {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"decodingInfo"}},"leading":[],"route":[{"member":"keySystemConfiguration","before":[["audio","Undefined"],["video","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::MediaCapabilities) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `MediaDecodingType.webrtc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaCapabilities.decodingInfo.configuration_parameter.type.webrtc_option`).
/// Made where the platform gives it: no call that takes it can be stopped before it runs, so nothing detects it.
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaDecodingTypeWebrtc {
    _detected: (),
}

/// Proof that the scope takes `MediaEncodingType.webrtc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaCapabilities.encodingInfo.configuration_parameter.type.webrtc_option`).
/// Made where the platform gives it: no call that takes it can be stopped before it runs, so nothing detects it.
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaEncodingTypeWebrtc {
    _detected: (),
}

/// Proof that the scope takes `NotificationOptions.actions`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.showNotification.options_actions_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationOptionsActions {
    _detected: (),
}

impl NotificationOptionsActions {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"showNotification"}},"leading":[{"Text":""}],"route":[{"member":"actions","before":[]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::ServiceWorkerRegistration) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `NotificationOptions.badge`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.showNotification.options_badge_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationOptionsBadge {
    _detected: (),
}

impl NotificationOptionsBadge {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"showNotification"}},"leading":[{"Text":""}],"route":[{"member":"badge","before":[["actions","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::ServiceWorkerRegistration) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `NotificationOptions.data`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.showNotification.options_data_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationOptionsData {
    _detected: (),
}

impl NotificationOptionsData {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"showNotification"}},"leading":[{"Text":""}],"route":[{"member":"data","before":[["actions","Undefined"],["badge","Undefined"],["body","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::ServiceWorkerRegistration) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `NotificationOptions.image`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.showNotification.options_image_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationOptionsImage {
    _detected: (),
}

impl NotificationOptionsImage {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"showNotification"}},"leading":[{"Text":""}],"route":[{"member":"image","before":[["actions","Undefined"],["badge","Undefined"],["body","Undefined"],["data","Undefined"],["dir","Undefined"],["icon","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::ServiceWorkerRegistration) -> Option<Self> {
        match target.absent {}
    }
}
