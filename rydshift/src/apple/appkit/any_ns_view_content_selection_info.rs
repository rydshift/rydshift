// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSViewContentSelectionInfo`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSViewContentSelectionInfo")
)]
pub struct AnyNsViewContentSelectionInfo {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsViewContentSelectionInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsViewContentSelectionInfo {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsViewContentSelectionInfo) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsViewContentSelectionInfo {
    /// An object that conforms to `AppKit.NSViewContentSelectionInfo` by `value`'s impl of `NsViewContentSelectionInfo`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsViewContentSelectionInfo>(
        main: MainThread,
        value: T,
    ) -> AnyNsViewContentSelectionInfo {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSViewContentSelectionInfo`, which a type conforms to through an adapter: `AnyNsViewContentSelectionInfo::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSViewContentSelectionInfo")
)]
pub trait NsViewContentSelectionInfo: Sized + 'static {}

/// `AppKit.NSViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSViewController", main_actor)
)]
pub struct NsViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsViewController {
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

    /// The value, where `object` is a `AppKit.NSViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsViewController {
    /// `AppKit.NSViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsViewController> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSViewController.nibBundle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nibBundle"))]
    pub fn nib_bundle(&self) -> Option<Bundle> {
        match self.absent {}
    }

    /// `AppKit.NSViewController.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSViewController.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSViewController.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> NsView {
        match self.absent {}
    }

    /// Sets `AppKit.NSViewController.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: &NsView) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSViewController.viewIfLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewIfLoaded"))]
    pub fn view_if_loaded(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSViewController.loadView()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadView()"))]
    pub fn load_view(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.loadViewIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadViewIfNeeded()"))]
    pub fn load_view_if_needed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.commitEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "commitEditing()"))]
    pub fn commit_editing(&self) -> bool {
        match self.absent {}
    }
}
