// What `window-management` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Screen {
    /// `Screen.isExtended`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.isExtended`).
    #[cfg_attr(rydshift, rydshift::host(getter = "isExtended"))]
    pub fn is_extended(&self, feature: crate::features::ScreenIsExtended) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Screen.onchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.change_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onchange"))]
    pub fn onchange(&self, feature: crate::features::ScreenOnchange) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Screen.onchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.change_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onchange"))]
    pub fn set_onchange(
        &self,
        feature: crate::features::ScreenOnchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Window {
    /// `Window.getScreenDetails`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.getScreenDetails`).
    #[cfg_attr(rydshift, rydshift::host(method = "getScreenDetails", throws, promise))]
    pub fn get_screen_details(
        &self,
        feature: crate::features::WindowGetScreenDetails,
    ) -> Promised<Result<EventTarget, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.setResizable`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Window.setResizable`).
    #[cfg_attr(rydshift, rydshift::host(method = "setResizable", throws, promise))]
    pub fn set_resizable(
        &self,
        feature: crate::features::WindowSetResizable,
        resizable: bool,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, resizable);
        match self.absent {}
    }
}

/// `ScreenDetails`: [MDN](https://developer.mozilla.org/docs/Web/API/ScreenDetails).
/// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetails`).
#[cfg_attr(rydshift, rydshift::host(interface = "ScreenDetails"))]
pub struct ScreenDetails {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for ScreenDetails {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for ScreenDetails {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ScreenDetails {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ScreenDetails {}

impl Handle for ScreenDetails {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ScreenDetails {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ScreenDetails"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ScreenDetails {
    /// `ScreenDetails.screens`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetails.screens`).
    #[cfg_attr(rydshift, rydshift::host(getter = "screens"))]
    pub fn screens(&self) -> Vec<ScreenDetailed> {
        match self.absent {}
    }

    /// `ScreenDetails.currentScreen`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetails.currentScreen`).
    #[cfg_attr(rydshift, rydshift::host(getter = "currentScreen"))]
    pub fn current_screen(&self) -> ScreenDetailed {
        match self.absent {}
    }

    /// `ScreenDetails.onscreenschange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetails.screenschange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onscreenschange"))]
    pub fn onscreenschange(&self) -> JsValue {
        match self.absent {}
    }

    /// `ScreenDetails.onscreenschange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetails.screenschange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onscreenschange"))]
    pub fn set_onscreenschange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `ScreenDetails.oncurrentscreenchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetails.currentscreenchange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oncurrentscreenchange"))]
    pub fn oncurrentscreenchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `ScreenDetails.oncurrentscreenchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetails.currentscreenchange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "oncurrentscreenchange"))]
    pub fn set_oncurrentscreenchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `ScreenDetailed`: [MDN](https://developer.mozilla.org/docs/Web/API/ScreenDetailed).
/// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed`).
#[cfg_attr(rydshift, rydshift::host(interface = "ScreenDetailed"))]
pub struct ScreenDetailed {
    pub(in crate::sys) parent: Screen,
}

impl std::ops::Deref for ScreenDetailed {
    type Target = Screen;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Screen {
        &self.parent
    }
}

impl Clone for ScreenDetailed {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ScreenDetailed {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ScreenDetailed {}

impl Handle for ScreenDetailed {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ScreenDetailed {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ScreenDetailed"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
