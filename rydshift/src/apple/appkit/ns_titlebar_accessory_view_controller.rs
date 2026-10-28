// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTitlebarAccessoryViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTitlebarAccessoryViewController", main_actor)
)]
pub struct NsTitlebarAccessoryViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTitlebarAccessoryViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTitlebarAccessoryViewController {
    /// The value as a `AppKit.NSViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view_controller(&self) -> NsViewController {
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

    /// The value, where `object` is a `AppKit.NSTitlebarAccessoryViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTitlebarAccessoryViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTitlebarAccessoryViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTitlebarAccessoryViewController {
    /// `AppKit.NSTitlebarAccessoryViewController.layoutAttribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutAttribute"))]
    pub fn layout_attribute(&self) -> NsLayoutConstraintAttribute {
        match self.absent {}
    }

    /// Sets `AppKit.NSTitlebarAccessoryViewController.layoutAttribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutAttribute", set))]
    pub fn set_layout_attribute(&self, value: NsLayoutConstraintAttribute) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.fullScreenMinHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fullScreenMinHeight"))]
    pub fn full_screen_min_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTitlebarAccessoryViewController.fullScreenMinHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fullScreenMinHeight", set))]
    pub fn set_full_screen_min_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTitlebarAccessoryViewController.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.automaticallyAdjustsSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "automaticallyAdjustsSize"))]
    pub fn automatically_adjusts_size(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTitlebarAccessoryViewController.automaticallyAdjustsSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyAdjustsSize", set)
    )]
    pub fn set_automatically_adjusts_size(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.viewWillAppear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillAppear()"))]
    pub fn view_will_appear(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.viewDidAppear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidAppear()"))]
    pub fn view_did_appear(&self) {
        match self.absent {}
    }
}

impl NsTitlebarAccessoryViewController {
    /// `AppKit.NSTitlebarAccessoryViewController.viewDidDisappear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidDisappear()"))]
    pub fn view_did_disappear(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<NsTitlebarAccessoryViewController> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTitlebarAccessoryViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTitlebarAccessoryViewController {
        main.never()
    }

    /// `AppKit.NSTitlebarAccessoryViewController.animator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animator()"))]
    pub fn animator(&self) -> NsTitlebarAccessoryViewController {
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.animationShouldStart(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animationShouldStart(_:)"))]
    pub fn animation_should_start(&self, animation: &NsAnimation) -> bool {
        let _ = animation;
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.animationDidStop(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animationDidStop(_:)"))]
    pub fn animation_did_stop(&self, animation: &NsAnimation) {
        let _ = animation;
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.animationDidEnd(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animationDidEnd(_:)"))]
    pub fn animation_did_end(&self, animation: &NsAnimation) {
        let _ = animation;
        match self.absent {}
    }
}

/// `AppKit.NSTitlebarSeparatorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTitlebarSeparatorStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTitlebarSeparatorStyle(pub isize);

impl NsTitlebarSeparatorStyle {
    /// `AppKit.NSTitlebarSeparatorStyle.automatic`.
    pub const AUTOMATIC: NsTitlebarSeparatorStyle = NsTitlebarSeparatorStyle(0);

    /// `AppKit.NSTitlebarSeparatorStyle.none`.
    pub const NONE: NsTitlebarSeparatorStyle = NsTitlebarSeparatorStyle(1);

    /// `AppKit.NSTitlebarSeparatorStyle.line`.
    pub const LINE: NsTitlebarSeparatorStyle = NsTitlebarSeparatorStyle(2);

    /// `AppKit.NSTitlebarSeparatorStyle.shadow`.
    pub const SHADOW: NsTitlebarSeparatorStyle = NsTitlebarSeparatorStyle(3);
}
