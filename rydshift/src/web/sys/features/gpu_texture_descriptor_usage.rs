// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope takes `GPUTextureDescriptor.usage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createTexture.descriptor_usage_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuTextureDescriptorUsage {
    _detected: (),
}

impl GpuTextureDescriptorUsage {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"createTexture"}},"leading":[],"route":[{"member":"usage","before":[["label","Undefined"],["dimension","Undefined"],["format",{"Text":"r8unorm"}],["mipLevelCount","Undefined"],["sampleCount","Undefined"],["size","Sequence"],["textureBindingViewDimension","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::GpuDevice) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `RTCConfiguration.iceCandidatePoolSize`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnection.RTCPeerConnection.configuration_iceCandidatePoolSize_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcConfigurationIceCandidatePoolSize {
    _detected: (),
}

impl RtcConfigurationIceCandidatePoolSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Constructor":{"interface":"RTCPeerConnection"}},"leading":[],"route":[{"member":"iceCandidatePoolSize","before":[["bundlePolicy","Undefined"],["certificates","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope takes `RTCRtpParameters.codecs`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.setParameters.parameters_codecs_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpParametersCodecs {
    _detected: (),
}

impl RtcRtpParametersCodecs {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"setParameters"}},"leading":[],"route":[{"member":"codecs","before":[]}],"value":null,"trailing":1}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::RtcRtpSender) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `RTCRtpSendParameters.degradationPreference`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.setParameters.parameters_degradationPreference_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpSendParametersDegradationPreference {
    _detected: (),
}

impl RtcRtpSendParametersDegradationPreference {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"setParameters"}},"leading":[],"route":[{"member":"degradationPreference","before":[["codecs","Sequence"],["headerExtensions","Sequence"],["rtcp",{"Object":[]}]]}],"value":null,"trailing":1}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::RtcRtpSender) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `RTCDegradationPreference.maintain-framerate-and-resolution`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCRtpSender.setParameters.parameters_degradationPreference_parameter.maintain-framerate-and-resolution_value`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcDegradationPreferenceMaintainFramerateAndResolution {
    _detected: (),
}

impl RtcDegradationPreferenceMaintainFramerateAndResolution {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"setParameters"}},"leading":[],"route":[{"member":"degradationPreference","before":[["codecs","Sequence"],["headerExtensions","Sequence"],["rtcp",{"Object":[]}]]}],"value":"maintain-framerate-and-resolution","trailing":1}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::RtcRtpSender) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `RTCRtpParameters.headerExtensions`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.setParameters.parameters_headerExtensions_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpParametersHeaderExtensions {
    _detected: (),
}

impl RtcRtpParametersHeaderExtensions {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"setParameters"}},"leading":[],"route":[{"member":"headerExtensions","before":[["codecs","Sequence"]]}],"value":null,"trailing":1}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::RtcRtpSender) -> Option<Self> {
        match target.absent {}
    }
}
