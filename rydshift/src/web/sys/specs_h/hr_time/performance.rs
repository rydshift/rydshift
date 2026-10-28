// What `hr-time` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Performance`: [MDN](https://developer.mozilla.org/docs/Web/API/Performance).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Performance"))]
pub struct Performance {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Performance {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Performance {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Performance {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Performance {}

impl Handle for Performance {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Performance {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Performance"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Performance {
    /// `Performance.now`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "now"))]
    pub fn now(&self) -> f64 {
        match self.absent {}
    }

    /// `Performance.timeOrigin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timeOrigin"))]
    pub fn time_origin(&self) -> f64 {
        match self.absent {}
    }

    /// `Performance.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

impl Window {
    /// `Window.performance`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "performance"))]
    pub fn performance(&self) -> Performance {
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.performance`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "performance"))]
    pub fn performance(&self) -> Performance {
        match self.absent {}
    }
}

impl Global {
    /// `Global.performance`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "performance"))]
    pub fn performance(&self) -> Performance {
        match self.absent {}
    }
}
