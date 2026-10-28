// What `screen-capture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MediaDevices {
    /// `MediaDevices.getDisplayMedia`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaDevices.getDisplayMedia`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getDisplayMedia", throws, promise)
    )]
    pub fn get_display_media(
        &self,
        feature: crate::web::sys::features::MediaDevicesGetDisplayMedia,
    ) -> Promised<Result<MediaStream, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaDevices.getDisplayMedia`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaDevices.getDisplayMedia`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getDisplayMedia", throws, promise)
    )]
    pub fn get_display_media_with_options(
        &self,
        feature: crate::web::sys::features::MediaDevicesGetDisplayMedia,
        options: &DisplayMediaStreamOptions,
    ) -> Promised<Result<MediaStream, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }
}

/// `CaptureController`: [MDN](https://developer.mozilla.org/docs/Web/API/CaptureController).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CaptureController"))]
pub struct CaptureController {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for CaptureController {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for CaptureController {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CaptureController {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CaptureController {}

impl Handle for CaptureController {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CaptureController {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CaptureController"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CaptureController {
    /// `new CaptureController(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.CaptureController`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CaptureController"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::CaptureController,
    ) -> CaptureController {
        let _ = feature;
        match scope.absent {}
    }

    /// `CaptureController.setFocusBehavior`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.setFocusBehavior`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setFocusBehavior", throws))]
    pub fn set_focus_behavior(
        &self,
        focus_behavior: CaptureStartFocusBehavior,
    ) -> Result<(), InvalidStateError> {
        let _ = focus_behavior;
        match self.absent {}
    }
}

/// The dictionary `DisplayMediaStreamOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct DisplayMediaStreamOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "video"))]
    pub video: Option<BooleanOrMediaTrackConstraints>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "audio"))]
    pub audio: Option<BooleanOrMediaTrackConstraints>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "controller"))]
    pub controller: Option<CaptureController>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "selfBrowserSurface"))]
    pub self_browser_surface: Option<SelfCapturePreferenceEnum>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "systemAudio"))]
    pub system_audio: Option<SystemAudioPreferenceEnum>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "windowAudio"))]
    pub window_audio: Option<WindowAudioPreferenceEnum>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "surfaceSwitching"))]
    pub surface_switching: Option<SurfaceSwitchingPreferenceEnum>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "monitorTypeSurfaces"))]
    pub monitor_type_surfaces: Option<MonitorTypeSurfacesEnum>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "audioSelection"))]
    pub audio_selection: Option<AudioSelectionPreferenceEnum>,
}

/// The enumeration `CaptureStartFocusBehavior`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CaptureStartFocusBehavior {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "focus-capturing-application"))]
    FocusCapturingApplication,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "focus-captured-surface"))]
    FocusCapturedSurface,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "no-focus-change"))]
    NoFocusChange,
}

/// The enumeration `SelfCapturePreferenceEnum`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SelfCapturePreferenceEnum {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "include"))]
    Include,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "exclude"))]
    Exclude,
}

/// The enumeration `SystemAudioPreferenceEnum`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SystemAudioPreferenceEnum {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "include"))]
    Include,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "exclude"))]
    Exclude,
}

/// The enumeration `WindowAudioPreferenceEnum`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WindowAudioPreferenceEnum {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "system"))]
    System,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "window"))]
    Window,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "exclude"))]
    Exclude,
}

/// The enumeration `SurfaceSwitchingPreferenceEnum`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SurfaceSwitchingPreferenceEnum {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "include"))]
    Include,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "exclude"))]
    Exclude,
}

/// The enumeration `MonitorTypeSurfacesEnum`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MonitorTypeSurfacesEnum {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "include"))]
    Include,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "exclude"))]
    Exclude,
}

/// The enumeration `AudioSelectionPreferenceEnum`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AudioSelectionPreferenceEnum {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "preferred"))]
    Preferred,
}
