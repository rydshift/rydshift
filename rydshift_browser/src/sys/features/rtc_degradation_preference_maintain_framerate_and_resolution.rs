// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope takes `RTCDegradationPreference.maintain-framerate-and-resolution`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCRtpSender.setParameters.parameters_degradationPreference_parameter.maintain-framerate-and-resolution_value`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcDegradationPreferenceMaintainFramerateAndResolution {
    _detected: (),
}

impl RtcDegradationPreferenceMaintainFramerateAndResolution {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"setParameters"}},"leading":[],"route":[{"member":"degradationPreference","before":[["codecs","Sequence"],["headerExtensions","Sequence"],["rtcp",{"Object":[]}]]}],"value":"maintain-framerate-and-resolution","trailing":1}]"#
        )
    )]
    pub fn detect(target: &crate::sys::RtcRtpSender) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `RTCRtpParameters.headerExtensions`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.setParameters.parameters_headerExtensions_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpParametersHeaderExtensions {
    _detected: (),
}

impl RtcRtpParametersHeaderExtensions {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"setParameters"}},"leading":[],"route":[{"member":"headerExtensions","before":[["codecs","Sequence"]]}],"value":null,"trailing":1}]"#
        )
    )]
    pub fn detect(target: &crate::sys::RtcRtpSender) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `RTCRtpParameters.rtcp`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.setParameters.parameters_rtcp_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpParametersRtcp {
    _detected: (),
}

impl RtcRtpParametersRtcp {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"setParameters"}},"leading":[],"route":[{"member":"rtcp","before":[["codecs","Sequence"],["headerExtensions","Sequence"]]}],"value":null,"trailing":1}]"#
        )
    )]
    pub fn detect(target: &crate::sys::RtcRtpSender) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `RequestDeviceOptions.exclusionFilters`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Bluetooth.requestDevice.options_exclusionFilters_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestDeviceOptionsExclusionFilters {
    _detected: (),
}

impl RequestDeviceOptionsExclusionFilters {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"requestDevice"}},"leading":[],"route":[{"member":"exclusionFilters","before":[["acceptAllDevices","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::Bluetooth) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `KeyframeEffectOptions.iterationComposite`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animate.options_iterationComposite_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyframeEffectOptionsIterationComposite {
    _detected: (),
}

impl KeyframeEffectOptionsIterationComposite {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"animate"}},"leading":["Null"],"route":[{"member":"iterationComposite","before":[["delay","Undefined"],["direction","Undefined"],["duration","Undefined"],["easing","Undefined"],["endDelay","Undefined"],["fill","Undefined"],["iterationStart","Undefined"],["iterations","Undefined"],["playbackRate","Undefined"],["composite","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::Element) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `KeyframeAnimationOptions.rangeEnd`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.animate.options_rangeEnd_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyframeAnimationOptionsRangeEnd {
    _detected: (),
}

impl KeyframeAnimationOptionsRangeEnd {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"animate"}},"leading":["Null"],"route":[{"member":"rangeEnd","before":[["delay","Undefined"],["direction","Undefined"],["duration","Undefined"],["easing","Undefined"],["endDelay","Undefined"],["fill","Undefined"],["iterationStart","Undefined"],["iterations","Undefined"],["playbackRate","Undefined"],["composite","Undefined"],["iterationComposite","Undefined"],["pseudoElement","Undefined"],["id","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::Element) -> Option<Self> {
        match target.absent {}
    }
}
