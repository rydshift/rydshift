// What `largest-contentful-paint` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `LargestContentfulPaint`: [MDN](https://developer.mozilla.org/docs/Web/API/LargestContentfulPaint).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "LargestContentfulPaint"))]
pub struct LargestContentfulPaint {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for LargestContentfulPaint {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for LargestContentfulPaint {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LargestContentfulPaint {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LargestContentfulPaint {}

impl Handle for LargestContentfulPaint {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LargestContentfulPaint {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "LargestContentfulPaint"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl LargestContentfulPaint {
    /// `LargestContentfulPaint.loadTime`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.loadTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loadTime"))]
    pub fn load_time(&self) -> f64 {
        match self.absent {}
    }

    /// `LargestContentfulPaint.renderTime`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.renderTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "renderTime"))]
    pub fn render_time(&self) -> f64 {
        match self.absent {}
    }

    /// `LargestContentfulPaint.size`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `LargestContentfulPaint.id`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `LargestContentfulPaint.url`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.url`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }

    /// `LargestContentfulPaint.element`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.element`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "element"))]
    pub fn element(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `LargestContentfulPaint.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}
