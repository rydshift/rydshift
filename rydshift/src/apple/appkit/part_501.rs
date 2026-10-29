// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsToolbarItemGroup {
    /// `AppKit.NSToolbarItemGroup.subitems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subitems"))]
    pub fn subitems(&self) -> Vec<NsToolbarItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItemGroup.subitems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subitems", set))]
    pub fn set_subitems(&self, value: &[&NsToolbarItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItemGroup.controlRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlRepresentation"))]
    pub fn control_representation(&self) -> NsToolbarItemGroupControlRepresentation {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItemGroup.controlRepresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "controlRepresentation", set)
    )]
    pub fn set_control_representation(&self, value: NsToolbarItemGroupControlRepresentation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItemGroup.selectionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionMode"))]
    pub fn selection_mode(&self) -> NsToolbarItemGroupSelectionMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItemGroup.selectionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionMode", set))]
    pub fn set_selection_mode(&self, value: NsToolbarItemGroupSelectionMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItemGroup.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex"))]
    pub fn selected_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItemGroup.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex", set))]
    pub fn set_selected_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItemGroup.setSelected(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelected(_:at:)"))]
    pub fn set_selected(&self, selected: bool, index: isize) {
        let _ = (selected, index);
        match self.absent {}
    }

    /// `AppKit.NSToolbarItemGroup.isSelected(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isSelected(at:)"))]
    pub fn is_selected(&self, index: isize) -> bool {
        let _ = index;
        match self.absent {}
    }
}

impl NsToolbarItemGroup {
    /// `AppKit.NSToolbarItemGroup.init(itemIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemIdentifier:)"))]
    pub fn with_item_identifier(
        main: MainThread,
        item_identifier: &NsToolbarItemIdentifier,
    ) -> NsToolbarItemGroup {
        let _ = item_identifier;
        main.never()
    }

    /// `AppKit.NSToolbarItemGroup.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsToolbarItemGroup {
        main.never()
    }
}

/// `AppKit.NSToolbarItemGroup.ControlRepresentation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSToolbarItemGroup.ControlRepresentation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsToolbarItemGroupControlRepresentation(pub isize);

impl NsToolbarItemGroupControlRepresentation {
    /// `AppKit.NSToolbarItemGroup.ControlRepresentation.automatic`.
    pub const AUTOMATIC: NsToolbarItemGroupControlRepresentation =
        NsToolbarItemGroupControlRepresentation(0);

    /// `AppKit.NSToolbarItemGroup.ControlRepresentation.expanded`.
    pub const EXPANDED: NsToolbarItemGroupControlRepresentation =
        NsToolbarItemGroupControlRepresentation(1);

    /// `AppKit.NSToolbarItemGroup.ControlRepresentation.collapsed`.
    pub const COLLAPSED: NsToolbarItemGroupControlRepresentation =
        NsToolbarItemGroupControlRepresentation(2);
}

/// `AppKit.NSToolbarItemGroup.SelectionMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSToolbarItemGroup.SelectionMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsToolbarItemGroupSelectionMode(pub isize);

impl NsToolbarItemGroupSelectionMode {
    /// `AppKit.NSToolbarItemGroup.SelectionMode.selectOne`.
    pub const SELECT_ONE: NsToolbarItemGroupSelectionMode = NsToolbarItemGroupSelectionMode(0);

    /// `AppKit.NSToolbarItemGroup.SelectionMode.selectAny`.
    pub const SELECT_ANY: NsToolbarItemGroupSelectionMode = NsToolbarItemGroupSelectionMode(1);

    /// `AppKit.NSToolbarItemGroup.SelectionMode.momentary`.
    pub const MOMENTARY: NsToolbarItemGroupSelectionMode = NsToolbarItemGroupSelectionMode(2);
}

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
