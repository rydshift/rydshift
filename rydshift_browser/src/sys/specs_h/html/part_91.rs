// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlLegendElement {
    /// `HTMLLegendElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLLegendElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLegendElement.align`).
    #[cfg_attr(rydshift, rydshift::web(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLegendElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLegendElement.align`).
    #[cfg_attr(rydshift, rydshift::web(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLSelectedContentElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLSelectedContentElement).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLSelectedContentElement`).
#[cfg_attr(rydshift, rydshift::web(interface = "HTMLSelectedContentElement"))]
pub struct HtmlSelectedContentElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlSelectedContentElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlSelectedContentElement {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlSelectedContentElement {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlSelectedContentElement {}

impl Handle for HtmlSelectedContentElement {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlSelectedContentElement {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "HTMLSelectedContentElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `ValidityState`: [MDN](https://developer.mozilla.org/docs/Web/API/ValidityState).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::web(interface = "ValidityState"))]
pub struct ValidityState {
    pub(in crate::sys) absent: Absent,
}

impl Clone for ValidityState {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ValidityState {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ValidityState {}

impl Handle for ValidityState {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ValidityState {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "ValidityState"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ValidityState {
    /// `ValidityState.valueMissing`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "valueMissing"))]
    pub fn value_missing(&self) -> bool {
        match self.absent {}
    }

    /// `ValidityState.typeMismatch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "typeMismatch"))]
    pub fn type_mismatch(&self) -> bool {
        match self.absent {}
    }

    /// `ValidityState.patternMismatch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "patternMismatch"))]
    pub fn pattern_mismatch(&self) -> bool {
        match self.absent {}
    }

    /// `ValidityState.tooLong`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "tooLong"))]
    pub fn too_long(&self) -> bool {
        match self.absent {}
    }

    /// `ValidityState.tooShort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "tooShort"))]
    pub fn too_short(&self) -> bool {
        match self.absent {}
    }

    /// `ValidityState.rangeUnderflow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "rangeUnderflow"))]
    pub fn range_underflow(&self) -> bool {
        match self.absent {}
    }

    /// `ValidityState.rangeOverflow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "rangeOverflow"))]
    pub fn range_overflow(&self) -> bool {
        match self.absent {}
    }

    /// `ValidityState.stepMismatch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "stepMismatch"))]
    pub fn step_mismatch(&self) -> bool {
        match self.absent {}
    }

    /// `ValidityState.badInput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "badInput"))]
    pub fn bad_input(&self) -> bool {
        match self.absent {}
    }

    /// `ValidityState.customError`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "customError"))]
    pub fn custom_error(&self) -> bool {
        match self.absent {}
    }
}

impl ValidityState {
    /// `ValidityState.valid`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "valid"))]
    pub fn valid(&self) -> bool {
        match self.absent {}
    }
}
