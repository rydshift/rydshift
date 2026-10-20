// What `webxr-ar-module` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrSession {
    /// `XRSession.environmentBlendMode`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.environmentBlendMode`).
    #[cfg_attr(rydshift, rydshift::host(getter = "environmentBlendMode"))]
    pub fn environment_blend_mode(
        &self,
        feature: crate::features::XrSessionEnvironmentBlendMode,
    ) -> XrEnvironmentBlendMode {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.interactionMode`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.interactionMode`).
    #[cfg_attr(rydshift, rydshift::host(getter = "interactionMode"))]
    pub fn interaction_mode(
        &self,
        feature: crate::features::XrSessionInteractionMode,
    ) -> XrInteractionMode {
        let _ = feature;
        match self.absent {}
    }
}

impl XrView {
    /// `XRView.isFirstPersonObserver`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.isFirstPersonObserver`).
    #[cfg_attr(rydshift, rydshift::host(getter = "isFirstPersonObserver"))]
    pub fn is_first_person_observer(
        &self,
        feature: crate::features::XrViewIsFirstPersonObserver,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }
}

/// The enumeration `XREnvironmentBlendMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrEnvironmentBlendMode {
    #[cfg_attr(rydshift, rydshift::host(value = "opaque"))]
    Opaque,
    #[cfg_attr(rydshift, rydshift::host(value = "alpha-blend"))]
    AlphaBlend,
    #[cfg_attr(rydshift, rydshift::host(value = "additive"))]
    Additive,
}

/// The enumeration `XRInteractionMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrInteractionMode {
    #[cfg_attr(rydshift, rydshift::host(value = "screen-space"))]
    ScreenSpace,
    #[cfg_attr(rydshift, rydshift::host(value = "world-space"))]
    WorldSpace,
}
