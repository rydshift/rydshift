// What `is-input-pending` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.scheduling`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.scheduling`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scheduling"))]
    pub fn scheduling(
        &self,
        feature: crate::web::sys::features::NavigatorScheduling,
    ) -> Scheduling {
        let _ = feature;
        match self.absent {}
    }
}

/// `Scheduling`: [MDN](https://developer.mozilla.org/docs/Web/API/Scheduling).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Scheduling`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Scheduling"))]
pub struct Scheduling {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Scheduling {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Scheduling {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Scheduling {}

impl Handle for Scheduling {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Scheduling {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Scheduling"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Scheduling {
    /// `Scheduling.isInputPending`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Scheduling.isInputPending`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isInputPending"))]
    pub fn is_input_pending(&self) -> bool {
        match self.absent {}
    }

    /// `Scheduling.isInputPending`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Scheduling.isInputPending`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isInputPending"))]
    pub fn is_input_pending_with_is_input_pending_options(
        &self,
        is_input_pending_options: &IsInputPendingOptions,
    ) -> bool {
        let _ = is_input_pending_options;
        match self.absent {}
    }
}

/// The dictionary `IsInputPendingOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IsInputPendingOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "includeContinuous"))]
    pub include_continuous: Option<bool>,
}
