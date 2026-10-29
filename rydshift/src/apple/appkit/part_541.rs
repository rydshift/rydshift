// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
