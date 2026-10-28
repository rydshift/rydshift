// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSToolbarItem.Identifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSToolbarItem.Identifier")
)]
pub struct NsToolbarItemIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for NsToolbarItemIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsToolbarItemIdentifier {
    /// `AppKit.NSToolbarItem.Identifier.space`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "space", main_actor))]
    pub fn space(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.flexibleSpace`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "flexibleSpace", main_actor)
    )]
    pub fn flexible_space(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.showColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showColors", main_actor)
    )]
    pub fn show_colors(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.showFonts`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showFonts", main_actor)
    )]
    pub fn show_fonts(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.print`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "print", main_actor))]
    pub fn print(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.toggleSidebar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "toggleSidebar", main_actor)
    )]
    pub fn toggle_sidebar(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.toggleInspector`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "toggleInspector", main_actor)
    )]
    pub fn toggle_inspector(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.cloudSharing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cloudSharing", main_actor)
    )]
    pub fn cloud_sharing(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.writingToolsItemIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "writingToolsItemIdentifier",
            main_actor,
            available = "macOS 15.2"
        )
    )]
    pub fn writing_tools_item_identifier(
        main: MainThread,
        since: SinceMacos15_2,
    ) -> NsToolbarItemIdentifier {
        let _ = since;
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.sidebarTrackingSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sidebarTrackingSeparator", main_actor)
    )]
    pub fn sidebar_tracking_separator(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }
}

impl NsToolbarItemIdentifier {
    /// `AppKit.NSToolbarItem.Identifier.inspectorTrackingSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inspectorTrackingSeparator", main_actor)
    )]
    pub fn inspector_tracking_separator(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: &str) -> NsToolbarItemIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsToolbarItemIdentifier {
        let _ = raw_value;
        main.never()
    }
}

/// `AppKit.NSToolbarItem.VisibilityPriority`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSToolbarItem.VisibilityPriority")
)]
pub struct NsToolbarItemVisibilityPriority {
    pub(crate) absent: Absent,
}

impl Clone for NsToolbarItemVisibilityPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsToolbarItemVisibilityPriority {
    /// `AppKit.NSToolbarItem.VisibilityPriority.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: isize) -> NsToolbarItemVisibilityPriority {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSToolbarItem.VisibilityPriority.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> NsToolbarItemVisibilityPriority {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSToolbarItem.VisibilityPriority.standard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "standard", main_actor)
    )]
    pub fn standard(main: MainThread) -> NsToolbarItemVisibilityPriority {
        main.never()
    }

    /// `AppKit.NSToolbarItem.VisibilityPriority.low`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "low", main_actor))]
    pub fn low(main: MainThread) -> NsToolbarItemVisibilityPriority {
        main.never()
    }

    /// `AppKit.NSToolbarItem.VisibilityPriority.high`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "high", main_actor))]
    pub fn high(main: MainThread) -> NsToolbarItemVisibilityPriority {
        main.never()
    }

    /// `AppKit.NSToolbarItem.VisibilityPriority.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "user", main_actor))]
    pub fn user(main: MainThread) -> NsToolbarItemVisibilityPriority {
        main.never()
    }
}

/// `AppKit.NSToolbarUserInfoKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSToolbarUserInfoKey")
)]
pub struct NsToolbarUserInfoKey {
    pub(crate) absent: Absent,
}

impl Clone for NsToolbarUserInfoKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsToolbarUserInfoKey {
    /// `AppKit.NSToolbarUserInfoKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsToolbarUserInfoKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSToolbarUserInfoKey.itemKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "itemKey"))]
    pub fn item_key(platform: Platform) -> NsToolbarUserInfoKey {
        platform.never()
    }

    /// `AppKit.NSToolbarUserInfoKey.newIndexKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "newIndexKey"))]
    pub fn new_index_key(platform: Platform) -> NsToolbarUserInfoKey {
        platform.never()
    }
}
