// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSWindow.Depth`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSWindow.Depth"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowDepth(pub i32);

impl NsWindowDepth {
    /// `AppKit.NSWindow.Depth.twentyfourBitRGB`.
    pub const TWENTYFOUR_BIT_RGB: NsWindowDepth = NsWindowDepth(520);

    /// `AppKit.NSWindow.Depth.sixtyfourBitRGB`.
    pub const SIXTYFOUR_BIT_RGB: NsWindowDepth = NsWindowDepth(528);

    /// `AppKit.NSWindow.Depth.onehundredtwentyeightBitRGB`.
    pub const ONEHUNDREDTWENTYEIGHT_BIT_RGB: NsWindowDepth = NsWindowDepth(544);
}

/// `AppKit.NSWindow.Level`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSWindow.Level"))]
pub struct NsWindowLevel {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowLevel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWindowLevel {
    /// `AppKit.NSWindow.Level.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: isize) -> NsWindowLevel {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSWindow.Level.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> NsWindowLevel {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSWindow.Level.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal", main_actor))]
    pub fn normal(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.floating`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "floating", main_actor)
    )]
    pub fn floating(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.submenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "submenu", main_actor)
    )]
    pub fn submenu(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.tornOffMenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "tornOffMenu", main_actor)
    )]
    pub fn torn_off_menu(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.mainMenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mainMenu", main_actor)
    )]
    pub fn main_menu(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.statusBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "statusBar", main_actor)
    )]
    pub fn status_bar(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.modalPanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "modalPanel", main_actor)
    )]
    pub fn modal_panel(main: MainThread) -> NsWindowLevel {
        main.never()
    }

    /// `AppKit.NSWindow.Level.popUpMenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "popUpMenu", main_actor)
    )]
    pub fn pop_up_menu(main: MainThread) -> NsWindowLevel {
        main.never()
    }
}

impl NsWindowLevel {
    /// `AppKit.NSWindow.Level.screenSaver`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "screenSaver", main_actor)
    )]
    pub fn screen_saver(main: MainThread) -> NsWindowLevel {
        main.never()
    }
}

/// `AppKit.NSWindow.NumberListOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWindow.NumberListOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowNumberListOptions(pub usize);

impl std::ops::BitOr for NsWindowNumberListOptions {
    type Output = NsWindowNumberListOptions;

    fn bitor(self, other: NsWindowNumberListOptions) -> NsWindowNumberListOptions {
        NsWindowNumberListOptions(self.0 | other.0)
    }
}

impl NsWindowNumberListOptions {
    /// `AppKit.NSWindow.NumberListOptions.allApplications`.
    pub const ALL_APPLICATIONS: NsWindowNumberListOptions = NsWindowNumberListOptions(1);

    /// `AppKit.NSWindow.NumberListOptions.allSpaces`.
    pub const ALL_SPACES: NsWindowNumberListOptions = NsWindowNumberListOptions(16);
}

/// `AppKit.NSWindow.OcclusionState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWindow.OcclusionState", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowOcclusionState(pub usize);

impl std::ops::BitOr for NsWindowOcclusionState {
    type Output = NsWindowOcclusionState;

    fn bitor(self, other: NsWindowOcclusionState) -> NsWindowOcclusionState {
        NsWindowOcclusionState(self.0 | other.0)
    }
}

impl NsWindowOcclusionState {
    /// `AppKit.NSWindow.OcclusionState.visible`.
    pub const VISIBLE: NsWindowOcclusionState = NsWindowOcclusionState(2);
}

/// `AppKit.NSWindow.OrderingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSWindow.OrderingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowOrderingMode(pub isize);

impl NsWindowOrderingMode {
    /// `AppKit.NSWindow.OrderingMode.above`.
    pub const ABOVE: NsWindowOrderingMode = NsWindowOrderingMode(1);

    /// `AppKit.NSWindow.OrderingMode.below`.
    pub const BELOW: NsWindowOrderingMode = NsWindowOrderingMode(-1);

    /// `AppKit.NSWindow.OrderingMode.out`.
    pub const OUT: NsWindowOrderingMode = NsWindowOrderingMode(0);
}

/// `any AppKit.NSWindowRestoration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSWindowRestoration")
)]
pub struct AnyNsWindowRestoration {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsWindowRestoration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsWindowRestoration {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsWindowRestoration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSWindow.SelectionDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWindow.SelectionDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowSelectionDirection(pub usize);

impl NsWindowSelectionDirection {
    /// `AppKit.NSWindow.SelectionDirection.directSelection`.
    pub const DIRECT_SELECTION: NsWindowSelectionDirection = NsWindowSelectionDirection(0);

    /// `AppKit.NSWindow.SelectionDirection.selectingNext`.
    pub const SELECTING_NEXT: NsWindowSelectionDirection = NsWindowSelectionDirection(1);

    /// `AppKit.NSWindow.SelectionDirection.selectingPrevious`.
    pub const SELECTING_PREVIOUS: NsWindowSelectionDirection = NsWindowSelectionDirection(2);
}

/// `AppKit.NSWindow.SharingType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSWindow.SharingType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowSharingType(pub usize);
