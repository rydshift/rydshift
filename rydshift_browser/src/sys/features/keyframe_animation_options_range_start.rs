// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope takes `KeyframeAnimationOptions.rangeStart`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.animate.options_rangeStart_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyframeAnimationOptionsRangeStart {
    _detected: (),
}

impl KeyframeAnimationOptionsRangeStart {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"animate"}},"leading":["Null"],"route":[{"member":"rangeStart","before":[["delay","Undefined"],["direction","Undefined"],["duration","Undefined"],["easing","Undefined"],["endDelay","Undefined"],["fill","Undefined"],["iterationStart","Undefined"],["iterations","Undefined"],["playbackRate","Undefined"],["composite","Undefined"],["iterationComposite","Undefined"],["pseudoElement","Undefined"],["id","Undefined"],["rangeEnd","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::Element) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `KeyframeAnimationOptions.timeline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.animate.options_timeline_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyframeAnimationOptionsTimeline {
    _detected: (),
}

impl KeyframeAnimationOptionsTimeline {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"animate"}},"leading":["Null"],"route":[{"member":"timeline","before":[["delay","Undefined"],["direction","Undefined"],["duration","Undefined"],["easing","Undefined"],["endDelay","Undefined"],["fill","Undefined"],["iterationStart","Undefined"],["iterations","Undefined"],["playbackRate","Undefined"],["composite","Undefined"],["iterationComposite","Undefined"],["pseudoElement","Undefined"],["id","Undefined"],["rangeEnd","Undefined"],["rangeStart","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::Element) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `NotificationOptions.actions`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.showNotification.options_actions_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationOptionsActions {
    _detected: (),
}

impl NotificationOptionsActions {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"showNotification"}},"leading":[{"Text":""}],"route":[{"member":"actions","before":[]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::ServiceWorkerRegistration) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `NotificationOptions.badge`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.showNotification.options_badge_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationOptionsBadge {
    _detected: (),
}

impl NotificationOptionsBadge {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"showNotification"}},"leading":[{"Text":""}],"route":[{"member":"badge","before":[["actions","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::ServiceWorkerRegistration) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `NotificationOptions.data`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.showNotification.options_data_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationOptionsData {
    _detected: (),
}

impl NotificationOptionsData {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"showNotification"}},"leading":[{"Text":""}],"route":[{"member":"data","before":[["actions","Undefined"],["badge","Undefined"],["body","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::ServiceWorkerRegistration) -> Option<Self> {
        match target.absent {}
    }
}
