// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    rydshift_tool::apple(structure = "AppKit.NSWindow.NumberListOptions")
)]
pub struct NsWindowNumberListOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowNumberListOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWindowNumberListOptions {
    /// `AppKit.NSWindow.NumberListOptions.allApplications`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allApplications", main_actor)
    )]
    pub fn all_applications(main: MainThread) -> NsWindowNumberListOptions {
        main.never()
    }

    /// `AppKit.NSWindow.NumberListOptions.allSpaces`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allSpaces", main_actor)
    )]
    pub fn all_spaces(main: MainThread) -> NsWindowNumberListOptions {
        main.never()
    }
}

/// `AppKit.NSWindow.OcclusionState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSWindow.OcclusionState")
)]
pub struct NsWindowOcclusionState {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowOcclusionState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWindowOcclusionState {
    /// `AppKit.NSWindow.OcclusionState.visible`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "visible", main_actor)
    )]
    pub fn visible(main: MainThread) -> NsWindowOcclusionState {
        main.never()
    }
}

/// `AppKit.NSWindow.OrderingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSWindow.OrderingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowOrderingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "above"))]
    Above,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "below"))]
    Below,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "out"))]
    Out,
}

/// `AppKit.NSWindow.SelectionDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSWindow.SelectionDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowSelectionDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "directSelection"))]
    DirectSelection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectingNext"))]
    SelectingNext,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectingPrevious"))]
    SelectingPrevious,
}

/// `AppKit.NSWindow.SharingType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSWindow.SharingType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowSharingType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "readOnly"))]
    ReadOnly,
}

/// `AppKit.NSWindow.StyleMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSWindow.StyleMask")
)]
pub struct NsWindowStyleMask {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowStyleMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
