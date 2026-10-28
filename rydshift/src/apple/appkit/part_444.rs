// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsToolbarItem {
    /// `AppKit.NSToolbarItem.visibilityPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibilityPriority"))]
    pub fn visibility_priority(&self) -> NsToolbarItemVisibilityPriority {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.visibilityPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibilityPriority", set))]
    pub fn set_visibility_priority(&self, value: &NsToolbarItemVisibilityPriority) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.validate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validate()"))]
    pub fn validate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.autovalidates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autovalidates"))]
    pub fn autovalidates(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.autovalidates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autovalidates", set))]
    pub fn set_autovalidates(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsToolbarItem {
        main.never()
    }

    /// `AppKit.NSToolbarItem.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }
}

/// `AppKit.NSToolbarItemGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSToolbarItemGroup", main_actor)
)]
pub struct NsToolbarItemGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsToolbarItemGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsToolbarItemGroup {
    /// The value as a `AppKit.NSToolbarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_toolbar_item(&self) -> NsToolbarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSToolbarItemGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsToolbarItemGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsToolbarItemGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
    rydshift_tool::apple(cases = "AppKit.NSToolbarItemGroup.ControlRepresentation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsToolbarItemGroupControlRepresentation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "expanded"))]
    Expanded,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "collapsed"))]
    Collapsed,
}

/// `AppKit.NSToolbarItemGroup.SelectionMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSToolbarItemGroup.SelectionMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsToolbarItemGroupSelectionMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectOne"))]
    SelectOne,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectAny"))]
    SelectAny,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "momentary"))]
    Momentary,
}
