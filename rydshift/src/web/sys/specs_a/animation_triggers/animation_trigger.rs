// What `animation-triggers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AnimationTrigger`: [MDN](https://developer.mozilla.org/docs/Web/API/AnimationTrigger).
/// Shipped by Blink, not by every engine (browser-compat-data `api.AnimationTrigger`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AnimationTrigger"))]
pub struct AnimationTrigger {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AnimationTrigger {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AnimationTrigger {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AnimationTrigger {}

impl Handle for AnimationTrigger {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AnimationTrigger {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AnimationTrigger"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
