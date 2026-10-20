// What `fullscreen` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.requestFullscreen`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.requestFullscreen`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestFullscreen", throws, promise)
    )]
    pub fn request_fullscreen(
        &self,
        feature: crate::features::ElementRequestFullscreen,
    ) -> Option<Promised<Result<(), TypeError>>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.requestFullscreen`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.requestFullscreen`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestFullscreen", throws, promise)
    )]
    pub fn request_fullscreen_with_options(
        &self,
        feature: crate::features::ElementRequestFullscreen,
        options: &FullscreenOptions,
    ) -> Option<Promised<Result<(), TypeError>>> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `Element.onfullscreenchange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.fullscreenchange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onfullscreenchange"))]
    pub fn onfullscreenchange(
        &self,
        feature: crate::features::ElementOnfullscreenchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.onfullscreenchange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.fullscreenchange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onfullscreenchange"))]
    pub fn set_onfullscreenchange(
        &self,
        feature: crate::features::ElementOnfullscreenchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.onfullscreenerror`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.fullscreenerror_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onfullscreenerror"))]
    pub fn onfullscreenerror(&self, feature: crate::features::ElementOnfullscreenerror) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.onfullscreenerror`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.fullscreenerror_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onfullscreenerror"))]
    pub fn set_onfullscreenerror(
        &self,
        feature: crate::features::ElementOnfullscreenerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `FullscreenOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct FullscreenOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "keyboardLock"))]
    pub keyboard_lock: Option<FullscreenKeyboardLock>,
    #[cfg_attr(rydshift, rydshift::host(member = "navigationUI"))]
    pub navigation_ui: Option<FullscreenNavigationUi>,
    #[cfg_attr(rydshift, rydshift::host(member = "screen"))]
    pub screen: Option<ScreenDetailed>,
}

/// The enumeration `FullscreenKeyboardLock`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FullscreenKeyboardLock {
    #[cfg_attr(rydshift, rydshift::host(value = "browser"))]
    Browser,
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
}

/// The enumeration `FullscreenNavigationUI`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FullscreenNavigationUi {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::host(value = "show"))]
    Show,
    #[cfg_attr(rydshift, rydshift::host(value = "hide"))]
    Hide,
}
