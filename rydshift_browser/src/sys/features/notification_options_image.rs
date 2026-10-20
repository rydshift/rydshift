// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope takes `NotificationOptions.image`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.showNotification.options_image_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationOptionsImage {
    _detected: (),
}

impl NotificationOptionsImage {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"showNotification"}},"leading":[{"Text":""}],"route":[{"member":"image","before":[["actions","Undefined"],["badge","Undefined"],["body","Undefined"],["data","Undefined"],["dir","Undefined"],["icon","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::ServiceWorkerRegistration) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `NotificationOptions.renotify`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.showNotification.options_renotify_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationOptionsRenotify {
    _detected: (),
}

impl NotificationOptionsRenotify {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"showNotification"}},"leading":[{"Text":""}],"route":[{"member":"renotify","before":[["actions","Undefined"],["badge","Undefined"],["body","Undefined"],["data","Undefined"],["dir","Undefined"],["icon","Undefined"],["image","Undefined"],["lang","Undefined"],["navigate","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::ServiceWorkerRegistration) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `NotificationOptions.requireInteraction`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.showNotification.options_requireInteraction_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationOptionsRequireInteraction {
    _detected: (),
}

impl NotificationOptionsRequireInteraction {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"showNotification"}},"leading":[{"Text":""}],"route":[{"member":"requireInteraction","before":[["actions","Undefined"],["badge","Undefined"],["body","Undefined"],["data","Undefined"],["dir","Undefined"],["icon","Undefined"],["image","Undefined"],["lang","Undefined"],["navigate","Undefined"],["renotify","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::ServiceWorkerRegistration) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `AudioEncoderConfig.bitrateMode`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.configure.bitrateMode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioEncoderConfigBitrateMode {
    _detected: (),
}

impl AudioEncoderConfigBitrateMode {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"configure"}},"leading":[],"route":[{"member":"bitrateMode","before":[["aac","Undefined"],["bitrate","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::AudioEncoder) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `AudioEncoderConfig.opus`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.configure.opus`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioEncoderConfigOpus {
    _detected: (),
}

impl AudioEncoderConfigOpus {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"configure"}},"leading":[],"route":[{"member":"opus","before":[["aac","Undefined"],["bitrate","Undefined"],["bitrateMode","Undefined"],["codec",{"Text":""}],["flac","Undefined"],["numberOfChannels","Zero"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::AudioEncoder) -> Option<Self> {
        match target.absent {}
    }
}
