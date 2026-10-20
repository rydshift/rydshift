// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlProgressElement {
    /// `HTMLProgressElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLProgressElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLProgressElement.max`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "max"))]
    pub fn max(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLProgressElement.max`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "max"))]
    pub fn set_max(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLProgressElement.position`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "position"))]
    pub fn position(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLProgressElement.labels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "labels"))]
    pub fn labels(&self) -> NodeList {
        match self.absent {}
    }
}

/// `HTMLMeterElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLMeterElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLMeterElement"))]
pub struct HtmlMeterElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlMeterElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlMeterElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlMeterElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlMeterElement {}

impl Handle for HtmlMeterElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlMeterElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLMeterElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlMeterElement {
    /// `HTMLMeterElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMeterElement.min`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "min"))]
    pub fn min(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.min`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "min"))]
    pub fn set_min(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMeterElement.max`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "max"))]
    pub fn max(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.max`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "max"))]
    pub fn set_max(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMeterElement.low`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "low"))]
    pub fn low(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.low`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "low"))]
    pub fn set_low(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMeterElement.high`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "high"))]
    pub fn high(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.high`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "high"))]
    pub fn set_high(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlMeterElement {
    /// `HTMLMeterElement.optimum`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "optimum"))]
    pub fn optimum(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMeterElement.optimum`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "optimum"))]
    pub fn set_optimum(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMeterElement.labels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "labels"))]
    pub fn labels(&self) -> NodeList {
        match self.absent {}
    }
}
