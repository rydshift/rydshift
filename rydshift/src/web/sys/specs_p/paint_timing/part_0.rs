// What `paint-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PerformanceElementTiming {
    /// `PerformanceElementTiming.paintTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.paintTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paintTime"))]
    pub fn paint_time(
        &self,
        feature: crate::web::sys::features::PerformanceElementTimingPaintTime,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceElementTiming.presentationTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.presentationTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "presentationTime"))]
    pub fn presentation_time(
        &self,
        feature: crate::web::sys::features::PerformanceElementTimingPresentationTime,
    ) -> Option<f64> {
        let _ = feature;
        match self.absent {}
    }
}

impl LargestContentfulPaint {
    /// `LargestContentfulPaint.paintTime`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.paintTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paintTime"))]
    pub fn paint_time(
        &self,
        feature: crate::web::sys::features::LargestContentfulPaintPaintTime,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `LargestContentfulPaint.presentationTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LargestContentfulPaint.presentationTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "presentationTime"))]
    pub fn presentation_time(
        &self,
        feature: crate::web::sys::features::LargestContentfulPaintPresentationTime,
    ) -> Option<f64> {
        let _ = feature;
        match self.absent {}
    }
}

impl PerformanceLongAnimationFrameTiming {
    /// `PerformanceLongAnimationFrameTiming.paintTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.paintTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paintTime"))]
    pub fn paint_time(
        &self,
        feature: crate::web::sys::features::PerformanceLongAnimationFrameTimingPaintTime,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceLongAnimationFrameTiming.presentationTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.presentationTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "presentationTime"))]
    pub fn presentation_time(
        &self,
        feature: crate::web::sys::features::PerformanceLongAnimationFrameTimingPresentationTime,
    ) -> Option<f64> {
        let _ = feature;
        match self.absent {}
    }
}

/// `PerformancePaintTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformancePaintTiming).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformancePaintTiming"))]
pub struct PerformancePaintTiming {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformancePaintTiming {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformancePaintTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformancePaintTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformancePaintTiming {}

impl Handle for PerformancePaintTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformancePaintTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformancePaintTiming"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformancePaintTiming {
    /// `PerformancePaintTiming.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }

    /// `PerformancePaintTiming.paintTime`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformancePaintTiming.paintTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paintTime"))]
    pub fn paint_time(
        &self,
        feature: crate::web::sys::features::PerformancePaintTimingPaintTime,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformancePaintTiming.presentationTime`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformancePaintTiming.presentationTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "presentationTime"))]
    pub fn presentation_time(
        &self,
        feature: crate::web::sys::features::PerformancePaintTimingPresentationTime,
    ) -> Option<f64> {
        let _ = feature;
        match self.absent {}
    }
}

impl InteractionContentfulPaint {
    /// `InteractionContentfulPaint.paintTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.InteractionContentfulPaint.paintTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paintTime"))]
    pub fn paint_time(&self) -> f64 {
        match self.absent {}
    }

    /// `InteractionContentfulPaint.presentationTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.InteractionContentfulPaint.presentationTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "presentationTime"))]
    pub fn presentation_time(&self) -> Option<f64> {
        match self.absent {}
    }
}

impl PerformanceSoftNavigation {
    /// `PerformanceSoftNavigation.paintTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceSoftNavigation.paintTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paintTime"))]
    pub fn paint_time(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceSoftNavigation.presentationTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceSoftNavigation.presentationTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "presentationTime"))]
    pub fn presentation_time(&self) -> Option<f64> {
        match self.absent {}
    }
}
