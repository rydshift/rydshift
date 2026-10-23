// What `is-input-pending` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.scheduling`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.scheduling`).
    #[cfg_attr(rydshift, rydshift::host(getter = "scheduling"))]
    pub fn scheduling(&self, feature: crate::features::NavigatorScheduling) -> Scheduling {
        let _ = feature;
        match self.absent {}
    }
}

/// `Scheduling`: [MDN](https://developer.mozilla.org/docs/Web/API/Scheduling).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Scheduling`).
#[cfg_attr(rydshift, rydshift::host(interface = "Scheduling"))]
pub struct Scheduling {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Scheduling {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Scheduling {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Scheduling {}

impl Handle for Scheduling {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Scheduling {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Scheduling"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Scheduling {
    /// `Scheduling.isInputPending`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Scheduling.isInputPending`).
    #[cfg_attr(rydshift, rydshift::host(method = "isInputPending"))]
    pub fn is_input_pending(&self) -> bool {
        match self.absent {}
    }

    /// `Scheduling.isInputPending`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Scheduling.isInputPending`).
    #[cfg_attr(rydshift, rydshift::host(method = "isInputPending"))]
    pub fn is_input_pending_with_is_input_pending_options(
        &self,
        is_input_pending_options: &IsInputPendingOptions,
    ) -> bool {
        let _ = is_input_pending_options;
        match self.absent {}
    }
}

/// The dictionary `IsInputPendingOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct IsInputPendingOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "includeContinuous"))]
    pub include_continuous: Option<bool>,
}
