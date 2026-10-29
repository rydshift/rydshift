// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsViewInvalidationsRestorableState {
    /// `AppKit.NSView.Invalidations.RestorableState.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> NsViewInvalidationsRestorableState {
        main.never()
    }

    /// `AppKit.NSView.Invalidations.RestorableState.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &NsView) {
        let _ = view;
        main.never()
    }
}

/// `any AppKit.NSViewLayerContentScaleDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSViewLayerContentScaleDelegate")
)]
pub struct AnyNsViewLayerContentScaleDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsViewLayerContentScaleDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsViewLayerContentScaleDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsViewLayerContentScaleDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsViewLayerContentScaleDelegate {
    /// An object that conforms to `AppKit.NSViewLayerContentScaleDelegate` by `value`'s impl of `NsViewLayerContentScaleDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsViewLayerContentScaleDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsViewLayerContentScaleDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSViewLayerContentScaleDelegate`, which a type conforms to through an adapter: `AnyNsViewLayerContentScaleDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSViewLayerContentScaleDelegate")
)]
pub trait NsViewLayerContentScaleDelegate: Sized + 'static {}

/// `AppKit.NSView.LayerContentsPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSView.LayerContentsPlacement")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsViewLayerContentsPlacement(pub isize);

impl NsViewLayerContentsPlacement {
    /// `AppKit.NSView.LayerContentsPlacement.scaleAxesIndependently`.
    pub const SCALE_AXES_INDEPENDENTLY: NsViewLayerContentsPlacement =
        NsViewLayerContentsPlacement(0);

    /// `AppKit.NSView.LayerContentsPlacement.scaleProportionallyToFit`.
    pub const SCALE_PROPORTIONALLY_TO_FIT: NsViewLayerContentsPlacement =
        NsViewLayerContentsPlacement(1);

    /// `AppKit.NSView.LayerContentsPlacement.scaleProportionallyToFill`.
    pub const SCALE_PROPORTIONALLY_TO_FILL: NsViewLayerContentsPlacement =
        NsViewLayerContentsPlacement(2);

    /// `AppKit.NSView.LayerContentsPlacement.center`.
    pub const CENTER: NsViewLayerContentsPlacement = NsViewLayerContentsPlacement(3);

    /// `AppKit.NSView.LayerContentsPlacement.top`.
    pub const TOP: NsViewLayerContentsPlacement = NsViewLayerContentsPlacement(4);

    /// `AppKit.NSView.LayerContentsPlacement.topRight`.
    pub const TOP_RIGHT: NsViewLayerContentsPlacement = NsViewLayerContentsPlacement(5);

    /// `AppKit.NSView.LayerContentsPlacement.right`.
    pub const RIGHT: NsViewLayerContentsPlacement = NsViewLayerContentsPlacement(6);

    /// `AppKit.NSView.LayerContentsPlacement.bottomRight`.
    pub const BOTTOM_RIGHT: NsViewLayerContentsPlacement = NsViewLayerContentsPlacement(7);

    /// `AppKit.NSView.LayerContentsPlacement.bottom`.
    pub const BOTTOM: NsViewLayerContentsPlacement = NsViewLayerContentsPlacement(8);

    /// `AppKit.NSView.LayerContentsPlacement.bottomLeft`.
    pub const BOTTOM_LEFT: NsViewLayerContentsPlacement = NsViewLayerContentsPlacement(9);

    /// `AppKit.NSView.LayerContentsPlacement.left`.
    pub const LEFT: NsViewLayerContentsPlacement = NsViewLayerContentsPlacement(10);

    /// `AppKit.NSView.LayerContentsPlacement.topLeft`.
    pub const TOP_LEFT: NsViewLayerContentsPlacement = NsViewLayerContentsPlacement(11);
}

/// `AppKit.NSView.LayerContentsRedrawPolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSView.LayerContentsRedrawPolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsViewLayerContentsRedrawPolicy(pub isize);

impl NsViewLayerContentsRedrawPolicy {
    /// `AppKit.NSView.LayerContentsRedrawPolicy.never`.
    pub const NEVER: NsViewLayerContentsRedrawPolicy = NsViewLayerContentsRedrawPolicy(0);

    /// `AppKit.NSView.LayerContentsRedrawPolicy.onSetNeedsDisplay`.
    pub const ON_SET_NEEDS_DISPLAY: NsViewLayerContentsRedrawPolicy =
        NsViewLayerContentsRedrawPolicy(1);

    /// `AppKit.NSView.LayerContentsRedrawPolicy.duringViewResize`.
    pub const DURING_VIEW_RESIZE: NsViewLayerContentsRedrawPolicy =
        NsViewLayerContentsRedrawPolicy(2);

    /// `AppKit.NSView.LayerContentsRedrawPolicy.beforeViewResize`.
    pub const BEFORE_VIEW_RESIZE: NsViewLayerContentsRedrawPolicy =
        NsViewLayerContentsRedrawPolicy(3);

    /// `AppKit.NSView.LayerContentsRedrawPolicy.crossfade`.
    pub const CROSSFADE: NsViewLayerContentsRedrawPolicy = NsViewLayerContentsRedrawPolicy(4);
}

/// `any AppKit.NSViewToolTipOwner`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSViewToolTipOwner"))]
pub struct AnyNsViewToolTipOwner {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsViewToolTipOwner {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsViewToolTipOwner {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsViewToolTipOwner) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSVisualEffectView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSVisualEffectView", main_actor)
)]
pub struct NsVisualEffectView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsVisualEffectView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsVisualEffectView {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSVisualEffectView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsVisualEffectView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsVisualEffectView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
