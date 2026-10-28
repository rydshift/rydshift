// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlInputElement {
    /// `HTMLInputElement.step`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "step"))]
    pub fn step(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.step`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "step"))]
    pub fn set_step(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.defaultValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "defaultValue"))]
    pub fn default_value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.defaultValue`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "defaultValue"))]
    pub fn set_default_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.valueAsDate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "valueAsDate", throws))]
    pub fn value_as_date(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `HTMLInputElement.valueAsDate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "valueAsDate", throws))]
    pub fn set_value_as_date(&self, value: &JsValue) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlInputElement {
    /// `HTMLInputElement.valueAsNumber`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "valueAsNumber"))]
    pub fn value_as_number(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLInputElement.valueAsNumber`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "valueAsNumber"))]
    pub fn set_value_as_number(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLInputElement.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.stepUp`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.stepUp`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stepUp"))]
    pub fn step_up(&self, feature: crate::web::sys::features::HtmlInputElementStepUp) {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLInputElement.stepUp`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.stepUp`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stepUp"))]
    pub fn step_up_with_n(
        &self,
        feature: crate::web::sys::features::HtmlInputElementStepUp,
        n: i32,
    ) {
        let _ = (feature, n);
        match self.absent {}
    }

    /// `HTMLInputElement.stepDown`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.stepDown`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stepDown", throws))]
    pub fn step_down(
        &self,
        feature: crate::web::sys::features::HtmlInputElementStepDown,
    ) -> Result<(), InvalidStateError> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLInputElement.stepDown`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.stepDown`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stepDown", throws))]
    pub fn step_down_with_n(
        &self,
        feature: crate::web::sys::features::HtmlInputElementStepDown,
        n: i32,
    ) -> Result<(), InvalidStateError> {
        let _ = (feature, n);
        match self.absent {}
    }

    /// `HTMLInputElement.willValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "willValidate"))]
    pub fn will_validate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLInputElement.validity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "validity"))]
    pub fn validity(&self) -> ValidityState {
        match self.absent {}
    }
}
