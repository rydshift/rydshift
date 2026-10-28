// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsVisualEffectView {
    /// `AppKit.NSVisualEffectView.material`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "material"))]
    pub fn material(&self) -> NsVisualEffectViewMaterial {
        match self.absent {}
    }

    /// Sets `AppKit.NSVisualEffectView.material`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "material", set))]
    pub fn set_material(&self, value: NsVisualEffectViewMaterial) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSVisualEffectView.interiorBackgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interiorBackgroundStyle"))]
    pub fn interior_background_style(&self) -> NsViewBackgroundStyle {
        match self.absent {}
    }

    /// `AppKit.NSVisualEffectView.blendingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blendingMode"))]
    pub fn blending_mode(&self) -> NsVisualEffectViewBlendingMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSVisualEffectView.blendingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blendingMode", set))]
    pub fn set_blending_mode(&self, value: NsVisualEffectViewBlendingMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSVisualEffectView.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsVisualEffectViewState {
        match self.absent {}
    }

    /// Sets `AppKit.NSVisualEffectView.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: NsVisualEffectViewState) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSVisualEffectView.maskImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maskImage"))]
    pub fn mask_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSVisualEffectView.maskImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maskImage", set))]
    pub fn set_mask_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSVisualEffectView.isEmphasized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmphasized"))]
    pub fn is_emphasized(&self) -> bool {
        match self.absent {}
    }
}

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
    rydshift_tool::apple(cases = "AppKit.NSVisualEffectView.BlendingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsVisualEffectViewBlendingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "behindWindow"))]
    BehindWindow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "withinWindow"))]
    WithinWindow,
}

/// `AppKit.NSVisualEffectView.Material`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSVisualEffectView.Material")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsVisualEffectViewMaterial {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "titlebar"))]
    Titlebar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selection"))]
    Selection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "menu"))]
    Menu,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "popover"))]
    Popover,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sidebar"))]
    Sidebar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "headerView"))]
    HeaderView,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sheet"))]
    Sheet,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "windowBackground"))]
    WindowBackground,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hudWindow"))]
    HudWindow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fullScreenUI"))]
    FullScreenUi,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "toolTip"))]
    ToolTip,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "contentBackground"))]
    ContentBackground,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "underWindowBackground"))]
    UnderWindowBackground,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "underPageBackground"))]
    UnderPageBackground,
}

/// `AppKit.NSVisualEffectView.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSVisualEffectView.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsVisualEffectViewState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "followsWindowActiveState"))]
    FollowsWindowActiveState,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "active"))]
    Active,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inactive"))]
    Inactive,
}
