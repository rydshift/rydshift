// What `intersection-observer` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl IntersectionObserverEntry {
    /// `new IntersectionObserverEntry(..)`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.IntersectionObserverEntry.IntersectionObserverEntry`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "IntersectionObserverEntry")
    )]
    pub fn new(
        scope: &Window,
        intersection_observer_entry_init: &IntersectionObserverEntryInit,
    ) -> IntersectionObserverEntry {
        let _ = intersection_observer_entry_init;
        match scope.absent {}
    }

    /// `IntersectionObserverEntry.time`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "time"))]
    pub fn time(&self) -> f64 {
        match self.absent {}
    }

    /// `IntersectionObserverEntry.rootBounds`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rootBounds"))]
    pub fn root_bounds(&self) -> Option<DomRectReadOnly> {
        match self.absent {}
    }

    /// `IntersectionObserverEntry.boundingClientRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "boundingClientRect"))]
    pub fn bounding_client_rect(&self) -> DomRectReadOnly {
        match self.absent {}
    }

    /// `IntersectionObserverEntry.intersectionRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "intersectionRect"))]
    pub fn intersection_rect(&self) -> DomRectReadOnly {
        match self.absent {}
    }

    /// `IntersectionObserverEntry.isIntersecting`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isIntersecting"))]
    pub fn is_intersecting(&self) -> bool {
        match self.absent {}
    }

    /// `IntersectionObserverEntry.isVisible`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserverEntry.isVisible`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isVisible"))]
    pub fn is_visible(
        &self,
        feature: crate::web::sys::features::IntersectionObserverEntryIsVisible,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `IntersectionObserverEntry.intersectionRatio`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "intersectionRatio"))]
    pub fn intersection_ratio(&self) -> f64 {
        match self.absent {}
    }

    /// `IntersectionObserverEntry.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(&self) -> Element {
        match self.absent {}
    }
}

/// The dictionary `IntersectionObserverInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IntersectionObserverInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "root"))]
    pub root: Option<Option<ElementOrDocument>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rootMargin"))]
    pub root_margin: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "scrollMargin"))]
    pub scroll_margin: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "threshold"))]
    pub threshold: Option<DoubleOrDoubleSequence>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "delay"))]
    pub delay: Option<i32>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "trackVisibility"))]
    pub track_visibility: Option<bool>,
}

/// The dictionary `IntersectionObserverEntryInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct IntersectionObserverEntryInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "time"))]
    pub time: f64,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rootBounds"))]
    pub root_bounds: Option<DomRectInit>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "boundingClientRect"))]
    pub bounding_client_rect: DomRectInit,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "intersectionRect"))]
    pub intersection_rect: DomRectInit,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isIntersecting"))]
    pub is_intersecting: bool,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isVisible"))]
    pub is_visible: bool,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "intersectionRatio"))]
    pub intersection_ratio: f64,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "target"))]
    pub target: Element,
}
