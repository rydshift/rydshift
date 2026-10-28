// What `soft-navigations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `InteractionContentfulPaint`: [MDN](https://developer.mozilla.org/docs/Web/API/InteractionContentfulPaint).
/// Shipped by Blink, not by every engine (browser-compat-data `api.InteractionContentfulPaint`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "InteractionContentfulPaint"))]
pub struct InteractionContentfulPaint {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for InteractionContentfulPaint {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for InteractionContentfulPaint {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for InteractionContentfulPaint {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for InteractionContentfulPaint {}

impl Handle for InteractionContentfulPaint {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for InteractionContentfulPaint {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "InteractionContentfulPaint")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl InteractionContentfulPaint {
    /// `InteractionContentfulPaint.largestContentfulPaint`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.InteractionContentfulPaint.largestContentfulPaint`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "largestContentfulPaint"))]
    pub fn largest_contentful_paint(&self) -> LargestContentfulPaint {
        match self.absent {}
    }

    /// `InteractionContentfulPaint.interactionId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.InteractionContentfulPaint.interactionId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "interactionId"))]
    pub fn interaction_id(&self) -> u64 {
        match self.absent {}
    }

    /// `InteractionContentfulPaint.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.InteractionContentfulPaint.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `PerformanceSoftNavigation`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceSoftNavigation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceSoftNavigation`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceSoftNavigation"))]
pub struct PerformanceSoftNavigation {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformanceSoftNavigation {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformanceSoftNavigation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceSoftNavigation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceSoftNavigation {}

impl Handle for PerformanceSoftNavigation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceSoftNavigation {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "PerformanceSoftNavigation")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceSoftNavigation {
    /// `PerformanceSoftNavigation.navigationType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceSoftNavigation.navigationType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "navigationType"))]
    pub fn navigation_type(&self) -> NavigationType {
        match self.absent {}
    }

    /// `PerformanceSoftNavigation.interactionId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceSoftNavigation.interactionId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "interactionId"))]
    pub fn interaction_id(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceSoftNavigation.getLargestInteractionContentfulPaint`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceSoftNavigation.getLargestInteractionContentfulPaint`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getLargestInteractionContentfulPaint")
    )]
    pub fn get_largest_interaction_contentful_paint(&self) -> Option<InteractionContentfulPaint> {
        match self.absent {}
    }

    /// `PerformanceSoftNavigation.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceSoftNavigation.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}
