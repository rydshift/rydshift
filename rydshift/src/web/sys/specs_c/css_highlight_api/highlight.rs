// What `css-highlight-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Highlight`: [MDN](https://developer.mozilla.org/docs/Web/API/Highlight).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Highlight"))]
pub struct Highlight {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Highlight {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Highlight {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Highlight {}

impl Handle for Highlight {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Highlight {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Highlight"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Highlight {
    /// `new Highlight(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.Highlight`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Highlight"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::Highlight,
        initial_ranges: &[AbstractRange],
    ) -> Highlight {
        let _ = (feature, initial_ranges);
        match scope.absent {}
    }

    /// `Highlight.size`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `Highlight.has`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.has`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, value: &AbstractRange) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `Highlight.values`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<AbstractRange> {
        match self.absent {}
    }

    /// `Highlight.add`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.add`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add"))]
    pub fn add(&self, value: &AbstractRange) -> Highlight {
        let _ = value;
        match self.absent {}
    }

    /// `Highlight.delete`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.delete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete"))]
    pub fn delete(&self, value: &AbstractRange) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `Highlight.clear`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.clear`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear"))]
    pub fn clear(&self) {
        match self.absent {}
    }

    /// `Highlight.priority`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.priority`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "priority"))]
    pub fn priority(&self) -> i32 {
        match self.absent {}
    }

    /// `Highlight.priority`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.priority`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "priority"))]
    pub fn set_priority(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `Highlight.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> HighlightType {
        match self.absent {}
    }
}

impl Highlight {
    /// `Highlight.type`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: HighlightType) {
        let _ = value;
        match self.absent {}
    }
}

/// `HighlightRegistry`: [MDN](https://developer.mozilla.org/docs/Web/API/HighlightRegistry).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HighlightRegistry"))]
pub struct HighlightRegistry {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for HighlightRegistry {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HighlightRegistry {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HighlightRegistry {}

impl Handle for HighlightRegistry {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HighlightRegistry {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HighlightRegistry"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
