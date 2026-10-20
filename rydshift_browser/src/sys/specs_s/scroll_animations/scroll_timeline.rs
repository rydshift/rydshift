// What `scroll-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ScrollTimeline`: [MDN](https://developer.mozilla.org/docs/Web/API/ScrollTimeline).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ScrollTimeline`).
#[cfg_attr(rydshift, rydshift::host(interface = "ScrollTimeline"))]
pub struct ScrollTimeline {
    pub(in crate::sys) parent: AnimationTimeline,
}

impl std::ops::Deref for ScrollTimeline {
    type Target = AnimationTimeline;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &AnimationTimeline {
        &self.parent
    }
}

impl Clone for ScrollTimeline {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ScrollTimeline {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ScrollTimeline {}

impl Handle for ScrollTimeline {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ScrollTimeline {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ScrollTimeline"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ScrollTimeline {
    /// `new ScrollTimeline(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ScrollTimeline.ScrollTimeline`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "ScrollTimeline"))]
    pub fn new(scope: &Window, feature: crate::features::ScrollTimeline) -> ScrollTimeline {
        let _ = feature;
        match scope.absent {}
    }

    /// `new ScrollTimeline(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ScrollTimeline.ScrollTimeline`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "ScrollTimeline"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::features::ScrollTimeline,
        options: &ScrollTimelineOptions,
    ) -> ScrollTimeline {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `ScrollTimeline.source`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ScrollTimeline.source`).
    #[cfg_attr(rydshift, rydshift::host(getter = "source"))]
    pub fn source(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `ScrollTimeline.axis`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ScrollTimeline.axis`).
    #[cfg_attr(rydshift, rydshift::host(getter = "axis"))]
    pub fn axis(&self) -> ScrollAxis {
        match self.absent {}
    }
}

/// `ViewTimeline`: [MDN](https://developer.mozilla.org/docs/Web/API/ViewTimeline).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ViewTimeline`).
#[cfg_attr(rydshift, rydshift::host(interface = "ViewTimeline"))]
pub struct ViewTimeline {
    pub(in crate::sys) parent: ScrollTimeline,
}

impl std::ops::Deref for ViewTimeline {
    type Target = ScrollTimeline;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &ScrollTimeline {
        &self.parent
    }
}

impl Clone for ViewTimeline {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ViewTimeline {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ViewTimeline {}

impl Handle for ViewTimeline {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ViewTimeline {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ViewTimeline"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ViewTimeline {
    /// `new ViewTimeline(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ViewTimeline.ViewTimeline`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "ViewTimeline", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::features::ViewTimeline,
        options: &ViewTimelineOptions,
    ) -> Result<ViewTimeline, JsError> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `ViewTimeline.subject`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ViewTimeline.subject`).
    #[cfg_attr(rydshift, rydshift::host(getter = "subject"))]
    pub fn subject(&self) -> Element {
        match self.absent {}
    }

    /// `ViewTimeline.startOffset`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ViewTimeline.startOffset`).
    #[cfg_attr(rydshift, rydshift::host(getter = "startOffset"))]
    pub fn start_offset(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `ViewTimeline.endOffset`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ViewTimeline.endOffset`).
    #[cfg_attr(rydshift, rydshift::host(getter = "endOffset"))]
    pub fn end_offset(&self) -> CssNumericValue {
        match self.absent {}
    }
}

/// The dictionary `ScrollTimelineOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ScrollTimelineOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: Option<Option<Element>>,
    #[cfg_attr(rydshift, rydshift::host(member = "axis"))]
    pub axis: Option<ScrollAxis>,
}

/// The enumeration `ScrollAxis`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollAxis {
    #[cfg_attr(rydshift, rydshift::host(value = "block"))]
    Block,
    #[cfg_attr(rydshift, rydshift::host(value = "inline"))]
    Inline,
    #[cfg_attr(rydshift, rydshift::host(value = "x"))]
    X,
    #[cfg_attr(rydshift, rydshift::host(value = "y"))]
    Y,
}
