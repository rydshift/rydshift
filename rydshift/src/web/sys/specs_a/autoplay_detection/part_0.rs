// What `autoplay-detection` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.getAutoplayPolicy`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.getAutoplayPolicy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAutoplayPolicy"))]
    pub fn get_autoplay_policy_with_autoplay_policy_media_type(
        &self,
        feature: crate::web::sys::features::NavigatorGetAutoplayPolicy,
        type_: AutoplayPolicyMediaType,
    ) -> AutoplayPolicy {
        let _ = (feature, type_);
        match self.absent {}
    }

    /// `Navigator.getAutoplayPolicy`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.getAutoplayPolicy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAutoplayPolicy"))]
    pub fn get_autoplay_policy_with_html_media_element(
        &self,
        feature: crate::web::sys::features::NavigatorGetAutoplayPolicy,
        element: &HtmlMediaElement,
    ) -> AutoplayPolicy {
        let _ = (feature, element);
        match self.absent {}
    }

    /// `Navigator.getAutoplayPolicy`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.getAutoplayPolicy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAutoplayPolicy"))]
    pub fn get_autoplay_policy_with_audio_context(
        &self,
        feature: crate::web::sys::features::NavigatorGetAutoplayPolicy,
        context: &AudioContext,
    ) -> AutoplayPolicy {
        let _ = (feature, context);
        match self.absent {}
    }
}

/// The enumeration `AutoplayPolicy`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AutoplayPolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "allowed"))]
    Allowed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "allowed-muted"))]
    AllowedMuted,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "disallowed"))]
    Disallowed,
}

/// The enumeration `AutoplayPolicyMediaType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AutoplayPolicyMediaType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "mediaelement"))]
    Mediaelement,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "audiocontext"))]
    Audiocontext,
}
