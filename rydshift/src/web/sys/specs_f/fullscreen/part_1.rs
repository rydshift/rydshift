// What `fullscreen` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.requestFullscreen`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.requestFullscreen`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestFullscreen", throws, promise)
    )]
    pub fn request_fullscreen(
        &self,
        feature: crate::web::sys::features::ElementRequestFullscreen,
    ) -> Option<Promised<Result<(), TypeError>>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.requestFullscreen`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.requestFullscreen`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestFullscreen", throws, promise)
    )]
    pub fn request_fullscreen_with_options(
        &self,
        feature: crate::web::sys::features::ElementRequestFullscreen,
        options: &FullscreenOptions,
    ) -> Option<Promised<Result<(), TypeError>>> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `Element.onfullscreenchange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.fullscreenchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onfullscreenchange"))]
    pub fn onfullscreenchange(
        &self,
        feature: crate::web::sys::features::ElementOnfullscreenchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.onfullscreenchange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.fullscreenchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onfullscreenchange"))]
    pub fn set_onfullscreenchange(
        &self,
        feature: crate::web::sys::features::ElementOnfullscreenchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.onfullscreenerror`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.fullscreenerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onfullscreenerror"))]
    pub fn onfullscreenerror(
        &self,
        feature: crate::web::sys::features::ElementOnfullscreenerror,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.onfullscreenerror`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.fullscreenerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onfullscreenerror"))]
    pub fn set_onfullscreenerror(
        &self,
        feature: crate::web::sys::features::ElementOnfullscreenerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `FullscreenOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct FullscreenOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "keyboardLock"))]
    pub keyboard_lock: Option<FullscreenKeyboardLock>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "navigationUI"))]
    pub navigation_ui: Option<FullscreenNavigationUi>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "screen"))]
    pub screen: Option<ScreenDetailed>,
}

/// The enumeration `FullscreenKeyboardLock`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FullscreenKeyboardLock {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "browser"))]
    Browser,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
}

/// The enumeration `FullscreenNavigationUI`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FullscreenNavigationUi {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "show"))]
    Show,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "hide"))]
    Hide,
}
