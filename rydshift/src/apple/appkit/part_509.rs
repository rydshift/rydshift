// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsWindowStyleMask {
    /// `AppKit.NSWindow.StyleMask.borderless`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "borderless", main_actor)
    )]
    pub fn borderless(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.titled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "titled", main_actor))]
    pub fn titled(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.closable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "closable", main_actor)
    )]
    pub fn closable(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.miniaturizable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "miniaturizable", main_actor)
    )]
    pub fn miniaturizable(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.resizable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "resizable", main_actor)
    )]
    pub fn resizable(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.unifiedTitleAndToolbar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unifiedTitleAndToolbar", main_actor)
    )]
    pub fn unified_title_and_toolbar(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.fullScreen`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreen", main_actor)
    )]
    pub fn full_screen(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.fullSizeContentView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullSizeContentView", main_actor)
    )]
    pub fn full_size_content_view(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.utilityWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "utilityWindow", main_actor)
    )]
    pub fn utility_window(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.docModalWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "docModalWindow", main_actor)
    )]
    pub fn doc_modal_window(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }
}

impl NsWindowStyleMask {
    /// `AppKit.NSWindow.StyleMask.nonactivatingPanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "nonactivatingPanel", main_actor)
    )]
    pub fn nonactivating_panel(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.hudWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hudWindow", main_actor)
    )]
    pub fn hud_window(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }
}

/// `AppKit.NSWindowTab`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSWindowTab"))]
pub struct NsWindowTab {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowTab {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWindowTab {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSWindowTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWindowTab> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWindowTab) -> bool {
        let _ = other;
        match self.absent {}
    }
}
