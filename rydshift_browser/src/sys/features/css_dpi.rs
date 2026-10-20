// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CSS.dpi`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dpi_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssDpi {
    _detected: (),
}

impl CssDpi {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dpi"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dpcm`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dpcm_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssDpcm {
    _detected: (),
}

impl CssDpcm {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dpcm"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dppx`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dppx_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssDppx {
    _detected: (),
}

impl CssDppx {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dppx"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.fr`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.fr_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFr {
    _detected: (),
}

impl CssFr {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.fr"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.registerProperty`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSS.registerProperty_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssRegisterProperty {
    _detected: (),
}

impl CssRegisterProperty {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.registerProperty"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope takes `GPUTextureDescriptor.usage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createTexture.descriptor_usage_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuTextureDescriptorUsage {
    _detected: (),
}

impl GpuTextureDescriptorUsage {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"createTexture"}},"leading":[],"route":[{"member":"usage","before":[["label","Undefined"],["dimension","Undefined"],["format",{"Text":"r8unorm"}],["mipLevelCount","Undefined"],["sampleCount","Undefined"],["size","Sequence"],["textureBindingViewDimension","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::GpuDevice) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `USBDeviceRequestOptions.exclusionFilters`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USB.requestDevice.options_exclusionFilters_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbDeviceRequestOptionsExclusionFilters {
    _detected: (),
}

impl UsbDeviceRequestOptionsExclusionFilters {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"requestDevice"}},"leading":[],"route":[{"member":"exclusionFilters","before":[]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::Usb) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `MediaDecodingConfiguration.keySystemConfiguration`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MediaCapabilities.decodingInfo.configuration_parameter.keySystemConfiguration`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaDecodingConfigurationKeySystemConfiguration {
    _detected: (),
}

impl MediaDecodingConfigurationKeySystemConfiguration {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"decodingInfo"}},"leading":[],"route":[{"member":"keySystemConfiguration","before":[["audio","Undefined"],["video","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::MediaCapabilities) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `MediaDecodingType.webrtc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaCapabilities.decodingInfo.configuration_parameter.type.webrtc_option`).
/// Made where the platform gives it: no call that takes it can be stopped before it runs, so nothing detects it.
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaDecodingTypeWebrtc {
    _detected: (),
}

/// Proof that the scope takes `MediaEncodingType.webrtc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaCapabilities.encodingInfo.configuration_parameter.type.webrtc_option`).
/// Made where the platform gives it: no call that takes it can be stopped before it runs, so nothing detects it.
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaEncodingTypeWebrtc {
    _detected: (),
}
