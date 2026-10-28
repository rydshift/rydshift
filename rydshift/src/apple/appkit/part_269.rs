// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenuItemBadge {
    /// `AppKit.NSMenuItemBadge.updates(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "updates(count:)"))]
    pub fn updates(platform: Platform, item_count: isize) -> NsMenuItemBadge {
        let _ = item_count;
        platform.never()
    }

    /// `AppKit.NSMenuItemBadge.newItems(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "newItems(count:)"))]
    pub fn new_items(platform: Platform, item_count: isize) -> NsMenuItemBadge {
        let _ = item_count;
        platform.never()
    }

    /// `AppKit.NSMenuItemBadge.alerts(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "alerts(count:)"))]
    pub fn alerts(platform: Platform, item_count: isize) -> NsMenuItemBadge {
        let _ = item_count;
        platform.never()
    }

    /// `AppKit.NSMenuItemBadge.init(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(count:)"))]
    pub fn with_count(platform: Platform, item_count: isize) -> NsMenuItemBadge {
        let _ = item_count;
        platform.never()
    }

    /// `AppKit.NSMenuItemBadge.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, string: &str) -> NsMenuItemBadge {
        let _ = string;
        platform.never()
    }

    /// `AppKit.NSMenuItemBadge.itemCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemCount"))]
    pub fn item_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSMenuItemBadge.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> NsMenuItemBadgeBadgeType {
        match self.absent {}
    }
}

/// `AppKit.NSMenuItemBadge.BadgeType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSMenuItemBadge.BadgeType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsMenuItemBadgeBadgeType(pub isize);

impl NsMenuItemBadgeBadgeType {
    /// `AppKit.NSMenuItemBadge.BadgeType.none`.
    pub const NONE: NsMenuItemBadgeBadgeType = NsMenuItemBadgeBadgeType(0);

    /// `AppKit.NSMenuItemBadge.BadgeType.updates`.
    pub const UPDATES: NsMenuItemBadgeBadgeType = NsMenuItemBadgeBadgeType(1);

    /// `AppKit.NSMenuItemBadge.BadgeType.newItems`.
    pub const NEW_ITEMS: NsMenuItemBadgeBadgeType = NsMenuItemBadgeBadgeType(2);

    /// `AppKit.NSMenuItemBadge.BadgeType.alerts`.
    pub const ALERTS: NsMenuItemBadgeBadgeType = NsMenuItemBadgeBadgeType(3);
}

/// `AppKit.NSMenuItemCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSMenuItemCell", main_actor)
)]
pub struct NsMenuItemCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsMenuItemCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsMenuItemCell {
    /// The value as a `AppKit.NSButtonCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_button_cell(&self) -> NsButtonCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMenuItemCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMenuItemCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMenuItemCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMenuItemCell {
    /// `AppKit.NSMenuItemCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsMenuItemCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSMenuItemCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsMenuItemCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSMenuItemCell.menuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuItem"))]
    pub fn menu_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItemCell.menuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuItem", set))]
    pub fn set_menu_item(&self, value: Option<&NsMenuItem>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.needsSizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsSizing"))]
    pub fn needs_sizing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItemCell.needsSizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsSizing", set))]
    pub fn set_needs_sizing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.calcSize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "calcSize()"))]
    pub fn calc_size(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.needsDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsDisplay"))]
    pub fn needs_display(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItemCell.needsDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsDisplay", set))]
    pub fn set_needs_display(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.stateImageWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stateImageWidth"))]
    pub fn state_image_width(&self) -> f64 {
        match self.absent {}
    }
}
