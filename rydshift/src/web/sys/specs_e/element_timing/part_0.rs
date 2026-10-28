// What `element-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.elementTiming`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.elementTiming`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "elementTiming"))]
    pub fn element_timing(
        &self,
        feature: crate::web::sys::features::ElementElementTiming,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.elementTiming`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.elementTiming`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "elementTiming"))]
    pub fn set_element_timing(
        &self,
        feature: crate::web::sys::features::ElementElementTiming,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `PerformanceElementTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceElementTiming).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceElementTiming"))]
pub struct PerformanceElementTiming {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformanceElementTiming {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformanceElementTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceElementTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceElementTiming {}

impl Handle for PerformanceElementTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceElementTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformanceElementTiming"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceElementTiming {
    /// `PerformanceElementTiming.renderTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.renderTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "renderTime"))]
    pub fn render_time(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceElementTiming.loadTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.loadTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loadTime"))]
    pub fn load_time(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceElementTiming.intersectionRect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.intersectionRect`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "intersectionRect"))]
    pub fn intersection_rect(&self) -> DomRectReadOnly {
        match self.absent {}
    }

    /// `PerformanceElementTiming.identifier`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.identifier`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceElementTiming.naturalWidth`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.naturalWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "naturalWidth"))]
    pub fn natural_width(&self) -> u32 {
        match self.absent {}
    }

    /// `PerformanceElementTiming.naturalHeight`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.naturalHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "naturalHeight"))]
    pub fn natural_height(&self) -> u32 {
        match self.absent {}
    }

    /// `PerformanceElementTiming.id`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceElementTiming.element`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.element`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "element"))]
    pub fn element(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `PerformanceElementTiming.url`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.url`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceElementTiming.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}
