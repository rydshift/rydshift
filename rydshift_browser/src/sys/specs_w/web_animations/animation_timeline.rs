// What `web-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AnimationTimeline`: [MDN](https://developer.mozilla.org/docs/Web/API/AnimationTimeline).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "AnimationTimeline"))]
pub struct AnimationTimeline {
    pub(in crate::sys) absent: Absent,
}

impl Clone for AnimationTimeline {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AnimationTimeline {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AnimationTimeline {}

impl Handle for AnimationTimeline {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AnimationTimeline {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "AnimationTimeline"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `DocumentTimeline`: [MDN](https://developer.mozilla.org/docs/Web/API/DocumentTimeline).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "DocumentTimeline"))]
pub struct DocumentTimeline {
    pub(in crate::sys) parent: AnimationTimeline,
}

impl std::ops::Deref for DocumentTimeline {
    type Target = AnimationTimeline;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &AnimationTimeline {
        &self.parent
    }
}

impl Clone for DocumentTimeline {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DocumentTimeline {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DocumentTimeline {}

impl Handle for DocumentTimeline {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DocumentTimeline {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "DocumentTimeline"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DocumentTimeline {
    /// `new DocumentTimeline(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "DocumentTimeline", throws))]
    pub fn new(scope: &Window) -> Result<DocumentTimeline, JsError> {
        match scope.absent {}
    }

    /// `new DocumentTimeline(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "DocumentTimeline", throws))]
    pub fn new_with_options(
        scope: &Window,
        options: &DocumentTimelineOptions,
    ) -> Result<DocumentTimeline, JsError> {
        let _ = options;
        match scope.absent {}
    }
}

/// `Animation`: [MDN](https://developer.mozilla.org/docs/Web/API/Animation).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "Animation"))]
pub struct Animation {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for Animation {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Animation {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Animation {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Animation {}

impl Handle for Animation {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Animation {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Animation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
