// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AudioParam`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioParam).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioParam"))]
pub struct AudioParam {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AudioParam {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioParam {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioParam {}

impl Handle for AudioParam {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioParam {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioParam"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioParam {
    /// `AudioParam.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> f32 {
        match self.absent {}
    }

    /// `AudioParam.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `AudioParam.automationRate`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.automationRate`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "automationRate"))]
    pub fn automation_rate(
        &self,
        feature: crate::web::sys::features::AudioParamAutomationRate,
    ) -> AutomationRate {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioParam.automationRate`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.automationRate`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "automationRate"))]
    pub fn set_automation_rate(
        &self,
        feature: crate::web::sys::features::AudioParamAutomationRate,
        value: AutomationRate,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `AudioParam.defaultValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "defaultValue"))]
    pub fn default_value(&self) -> f32 {
        match self.absent {}
    }

    /// `AudioParam.minValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "minValue"))]
    pub fn min_value(&self) -> f32 {
        match self.absent {}
    }

    /// `AudioParam.maxValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxValue"))]
    pub fn max_value(&self) -> f32 {
        match self.absent {}
    }

    /// `AudioParam.setValueAtTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setValueAtTime", throws))]
    pub fn set_value_at_time(&self, value: f32, start_time: f64) -> Result<AudioParam, JsError> {
        let _ = (value, start_time);
        match self.absent {}
    }

    /// `AudioParam.linearRampToValueAtTime`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.linearRampToValueAtTime`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "linearRampToValueAtTime", throws)
    )]
    pub fn linear_ramp_to_value_at_time(
        &self,
        feature: crate::web::sys::features::AudioParamLinearRampToValueAtTime,
        value: f32,
        end_time: f64,
    ) -> Result<AudioParam, JsError> {
        let _ = (feature, value, end_time);
        match self.absent {}
    }

    /// `AudioParam.exponentialRampToValueAtTime`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.exponentialRampToValueAtTime`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "exponentialRampToValueAtTime", throws)
    )]
    pub fn exponential_ramp_to_value_at_time(
        &self,
        feature: crate::web::sys::features::AudioParamExponentialRampToValueAtTime,
        value: f32,
        end_time: f64,
    ) -> Result<AudioParam, JsError> {
        let _ = (feature, value, end_time);
        match self.absent {}
    }
}

impl AudioParam {
    /// `AudioParam.setTargetAtTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTargetAtTime", throws))]
    pub fn set_target_at_time(
        &self,
        target: f32,
        start_time: f64,
        time_constant: f32,
    ) -> Result<AudioParam, JsError> {
        let _ = (target, start_time, time_constant);
        match self.absent {}
    }

    /// `AudioParam.setValueCurveAtTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setValueCurveAtTime", throws))]
    pub fn set_value_curve_at_time(
        &self,
        values: &[f32],
        start_time: f64,
        duration: f64,
    ) -> Result<AudioParam, JsError> {
        let _ = (values, start_time, duration);
        match self.absent {}
    }

    /// `AudioParam.cancelScheduledValues`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.cancelScheduledValues`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancelScheduledValues", throws))]
    pub fn cancel_scheduled_values(
        &self,
        feature: crate::web::sys::features::AudioParamCancelScheduledValues,
        cancel_time: f64,
    ) -> Result<AudioParam, JsError> {
        let _ = (feature, cancel_time);
        match self.absent {}
    }

    /// `AudioParam.cancelAndHoldAtTime`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.cancelAndHoldAtTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancelAndHoldAtTime"))]
    pub fn cancel_and_hold_at_time(
        &self,
        feature: crate::web::sys::features::AudioParamCancelAndHoldAtTime,
        cancel_time: f64,
    ) -> AudioParam {
        let _ = (feature, cancel_time);
        match self.absent {}
    }
}
