// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsVisualEffectView {
    /// Sets `AppKit.NSVisualEffectView.isEmphasized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmphasized", set))]
    pub fn set_is_emphasized(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSVisualEffectView.viewDidMoveToWindow()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidMoveToWindow()"))]
    pub fn view_did_move_to_window(&self) {
        match self.absent {}
    }

    /// `AppKit.NSVisualEffectView.viewWillMove(toWindow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillMove(toWindow:)"))]
    pub fn view_will_move(&self, new_window: Option<&NsWindow>) {
        let _ = new_window;
        match self.absent {}
    }

    /// `AppKit.NSVisualEffectView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsVisualEffectView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSVisualEffectView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsVisualEffectView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSVisualEffectView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsVisualEffectView {
        main.never()
    }
}

/// `AppKit.NSVisualEffectView.BlendingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSVisualEffectView.BlendingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsVisualEffectViewBlendingMode(pub isize);

impl NsVisualEffectViewBlendingMode {
    /// `AppKit.NSVisualEffectView.BlendingMode.behindWindow`.
    pub const BEHIND_WINDOW: NsVisualEffectViewBlendingMode = NsVisualEffectViewBlendingMode(0);

    /// `AppKit.NSVisualEffectView.BlendingMode.withinWindow`.
    pub const WITHIN_WINDOW: NsVisualEffectViewBlendingMode = NsVisualEffectViewBlendingMode(1);
}

/// `AppKit.NSVisualEffectView.Material`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSVisualEffectView.Material")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsVisualEffectViewMaterial(pub isize);

impl NsVisualEffectViewMaterial {
    /// `AppKit.NSVisualEffectView.Material.titlebar`.
    pub const TITLEBAR: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(3);

    /// `AppKit.NSVisualEffectView.Material.selection`.
    pub const SELECTION: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(4);

    /// `AppKit.NSVisualEffectView.Material.menu`.
    pub const MENU: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(5);

    /// `AppKit.NSVisualEffectView.Material.popover`.
    pub const POPOVER: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(6);

    /// `AppKit.NSVisualEffectView.Material.sidebar`.
    pub const SIDEBAR: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(7);

    /// `AppKit.NSVisualEffectView.Material.headerView`.
    pub const HEADER_VIEW: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(10);

    /// `AppKit.NSVisualEffectView.Material.sheet`.
    pub const SHEET: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(11);

    /// `AppKit.NSVisualEffectView.Material.windowBackground`.
    pub const WINDOW_BACKGROUND: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(12);

    /// `AppKit.NSVisualEffectView.Material.hudWindow`.
    pub const HUD_WINDOW: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(13);

    /// `AppKit.NSVisualEffectView.Material.fullScreenUI`.
    pub const FULL_SCREEN_UI: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(15);

    /// `AppKit.NSVisualEffectView.Material.toolTip`.
    pub const TOOL_TIP: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(17);

    /// `AppKit.NSVisualEffectView.Material.contentBackground`.
    pub const CONTENT_BACKGROUND: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(18);

    /// `AppKit.NSVisualEffectView.Material.underWindowBackground`.
    pub const UNDER_WINDOW_BACKGROUND: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(21);

    /// `AppKit.NSVisualEffectView.Material.underPageBackground`.
    pub const UNDER_PAGE_BACKGROUND: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(22);
}

/// `AppKit.NSVisualEffectView.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSVisualEffectView.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsVisualEffectViewState(pub isize);

impl NsVisualEffectViewState {
    /// `AppKit.NSVisualEffectView.State.followsWindowActiveState`.
    pub const FOLLOWS_WINDOW_ACTIVE_STATE: NsVisualEffectViewState = NsVisualEffectViewState(0);

    /// `AppKit.NSVisualEffectView.State.active`.
    pub const ACTIVE: NsVisualEffectViewState = NsVisualEffectViewState(1);

    /// `AppKit.NSVisualEffectView.State.inactive`.
    pub const INACTIVE: NsVisualEffectViewState = NsVisualEffectViewState(2);
}

/// `AppKit.NSWindow`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSWindow", main_actor))]
pub struct NsWindow {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsWindow {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsWindow {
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

    /// The value, where `object` is a `AppKit.NSWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWindow> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWindow) -> bool {
        let _ = other;
        match self.absent {}
    }
}
