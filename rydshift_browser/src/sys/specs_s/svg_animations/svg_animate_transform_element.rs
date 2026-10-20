// What `svg-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGAnimateTransformElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimateTransformElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGAnimateTransformElement"))]
pub struct SvgAnimateTransformElement {
    pub(in crate::sys) parent: SvgAnimationElement,
}

impl std::ops::Deref for SvgAnimateTransformElement {
    type Target = SvgAnimationElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgAnimationElement {
        &self.parent
    }
}

impl Clone for SvgAnimateTransformElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimateTransformElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimateTransformElement {}

impl Handle for SvgAnimateTransformElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimateTransformElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGAnimateTransformElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgsvgElement {
    /// `SVGSVGElement.pauseAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "pauseAnimations"))]
    pub fn pause_animations(&self) {
        match self.absent {}
    }

    /// `SVGSVGElement.unpauseAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "unpauseAnimations"))]
    pub fn unpause_animations(&self) {
        match self.absent {}
    }

    /// `SVGSVGElement.animationsPaused`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "animationsPaused"))]
    pub fn animations_paused(&self) -> bool {
        match self.absent {}
    }

    /// `SVGSVGElement.getCurrentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getCurrentTime"))]
    pub fn get_current_time(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGSVGElement.setCurrentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setCurrentTime"))]
    pub fn set_current_time(&self, seconds: f32) {
        let _ = seconds;
        match self.absent {}
    }
}
