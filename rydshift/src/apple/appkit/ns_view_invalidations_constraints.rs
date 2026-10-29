// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSView.Invalidations.Constraints`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.Invalidations.Constraints")
)]
pub struct NsViewInvalidationsConstraints {
    pub(crate) absent: Absent,
}

impl Clone for NsViewInvalidationsConstraints {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewInvalidationsConstraints {
    /// `AppKit.NSView.Invalidations.Constraints.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> NsViewInvalidationsConstraints {
        main.never()
    }

    /// `AppKit.NSView.Invalidations.Constraints.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &NsView) {
        let _ = view;
        main.never()
    }
}

/// `AppKit.NSView.Invalidations.Display`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.Invalidations.Display")
)]
pub struct NsViewInvalidationsDisplay {
    pub(crate) absent: Absent,
}

impl Clone for NsViewInvalidationsDisplay {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewInvalidationsDisplay {
    /// `AppKit.NSView.Invalidations.Display.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> NsViewInvalidationsDisplay {
        main.never()
    }

    /// `AppKit.NSView.Invalidations.Display.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &NsView) {
        let _ = view;
        main.never()
    }
}

/// `AppKit.NSView.Invalidations.IntrinsicContentSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.Invalidations.IntrinsicContentSize")
)]
pub struct NsViewInvalidationsIntrinsicContentSize {
    pub(crate) absent: Absent,
}

impl Clone for NsViewInvalidationsIntrinsicContentSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewInvalidationsIntrinsicContentSize {
    /// `AppKit.NSView.Invalidations.IntrinsicContentSize.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> NsViewInvalidationsIntrinsicContentSize {
        main.never()
    }

    /// `AppKit.NSView.Invalidations.IntrinsicContentSize.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &NsView) {
        let _ = view;
        main.never()
    }
}

/// `AppKit.NSView.Invalidations.Layout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.Invalidations.Layout")
)]
pub struct NsViewInvalidationsLayout {
    pub(crate) absent: Absent,
}

impl Clone for NsViewInvalidationsLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewInvalidationsLayout {
    /// `AppKit.NSView.Invalidations.Layout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> NsViewInvalidationsLayout {
        main.never()
    }

    /// `AppKit.NSView.Invalidations.Layout.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &NsView) {
        let _ = view;
        main.never()
    }
}

/// `AppKit.NSView.Invalidations.RestorableState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.Invalidations.RestorableState")
)]
pub struct NsViewInvalidationsRestorableState {
    pub(crate) absent: Absent,
}

impl Clone for NsViewInvalidationsRestorableState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
