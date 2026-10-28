// What `manifest-incubations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.onappinstalled`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.appinstalled_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onappinstalled"))]
    pub fn onappinstalled(
        &self,
        feature: crate::web::sys::features::WindowOnappinstalled,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onappinstalled`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.appinstalled_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onappinstalled"))]
    pub fn set_onappinstalled(
        &self,
        feature: crate::web::sys::features::WindowOnappinstalled,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.onbeforeinstallprompt`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.beforeinstallprompt_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbeforeinstallprompt"))]
    pub fn onbeforeinstallprompt(
        &self,
        feature: crate::web::sys::features::WindowOnbeforeinstallprompt,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onbeforeinstallprompt`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.beforeinstallprompt_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onbeforeinstallprompt"))]
    pub fn set_onbeforeinstallprompt(
        &self,
        feature: crate::web::sys::features::WindowOnbeforeinstallprompt,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `BeforeInstallPromptEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/BeforeInstallPromptEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BeforeInstallPromptEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BeforeInstallPromptEvent"))]
pub struct BeforeInstallPromptEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for BeforeInstallPromptEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for BeforeInstallPromptEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BeforeInstallPromptEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BeforeInstallPromptEvent {}

impl Handle for BeforeInstallPromptEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BeforeInstallPromptEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BeforeInstallPromptEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BeforeInstallPromptEvent {
    /// `new BeforeInstallPromptEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BeforeInstallPromptEvent.BeforeInstallPromptEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "BeforeInstallPromptEvent"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::BeforeInstallPromptEvent,
        type_: &str,
    ) -> BeforeInstallPromptEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new BeforeInstallPromptEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BeforeInstallPromptEvent.BeforeInstallPromptEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "BeforeInstallPromptEvent"))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::web::sys::features::BeforeInstallPromptEvent,
        type_: &str,
        event_init_dict: &EventInit,
    ) -> BeforeInstallPromptEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `BeforeInstallPromptEvent.prompt`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BeforeInstallPromptEvent.prompt`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "prompt", throws, promise))]
    pub fn prompt(
        &self,
        feature: crate::web::sys::features::BeforeInstallPromptEventPrompt,
    ) -> Promised<Result<PromptResponseObject, NotAllowedError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `PromptResponseObject`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PromptResponseObject {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "userChoice"))]
    pub user_choice: Option<AppBannerPromptOutcome>,
}

/// The enumeration `AppBannerPromptOutcome`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AppBannerPromptOutcome {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "accepted"))]
    Accepted,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "dismissed"))]
    Dismissed,
}
