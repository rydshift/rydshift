// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLMeterElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLMeterElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLMeterElement"))]
pub struct HtmlMeterElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlMeterElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlMeterElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlMeterElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlMeterElement {}

impl Handle for HtmlMeterElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlMeterElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLMeterElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlMeterElement {
    /// `HTMLMeterElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMeterElement.min`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "min"))]
    pub fn min(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.min`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "min"))]
    pub fn set_min(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMeterElement.max`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "max"))]
    pub fn max(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.max`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "max"))]
    pub fn set_max(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMeterElement.low`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "low"))]
    pub fn low(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.low`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "low"))]
    pub fn set_low(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMeterElement.high`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "high"))]
    pub fn high(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.high`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "high"))]
    pub fn set_high(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlMeterElement {
    /// `HTMLMeterElement.optimum`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "optimum"))]
    pub fn optimum(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.optimum`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "optimum"))]
    pub fn set_optimum(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMeterElement.labels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "labels"))]
    pub fn labels(&self) -> NodeList {
        match self.absent {}
    }
}

/// `HTMLFieldSetElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLFieldSetElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLFieldSetElement"))]
pub struct HtmlFieldSetElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlFieldSetElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlFieldSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlFieldSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlFieldSetElement {}

impl Handle for HtmlFieldSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlFieldSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLFieldSetElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
