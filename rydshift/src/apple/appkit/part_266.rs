// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSearchFieldCell {
    /// `AppKit.NSSearchFieldCell.cancelButtonRect(forBounds:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cancelButtonRect(forBounds:)")
    )]
    pub fn cancel_button_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.searchMenuTemplate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchMenuTemplate"))]
    pub fn search_menu_template(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchFieldCell.searchMenuTemplate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchMenuTemplate", set))]
    pub fn set_search_menu_template(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.sendsWholeSearchString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sendsWholeSearchString"))]
    pub fn sends_whole_search_string(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchFieldCell.sendsWholeSearchString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sendsWholeSearchString", set)
    )]
    pub fn set_sends_whole_search_string(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.maximumRecents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumRecents"))]
    pub fn maximum_recents(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchFieldCell.maximumRecents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumRecents", set))]
    pub fn set_maximum_recents(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.recentSearches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "recentSearches"))]
    pub fn recent_searches(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchFieldCell.recentSearches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "recentSearches", set))]
    pub fn set_recent_searches(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.sendsSearchStringImmediately`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sendsSearchStringImmediately")
    )]
    pub fn sends_search_string_immediately(&self) -> bool {
        match self.absent {}
    }
}

impl NsSearchFieldCell {
    /// Sets `AppKit.NSSearchFieldCell.sendsSearchStringImmediately`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sendsSearchStringImmediately", set)
    )]
    pub fn set_sends_search_string_immediately(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSearchFieldCell {
        main.never()
    }
}

/// `AppKit.NSSearchToolbarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSearchToolbarItem", main_actor)
)]
pub struct NsSearchToolbarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSearchToolbarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSearchToolbarItem {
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

    /// The value, where `object` is a `AppKit.NSSearchToolbarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSearchToolbarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSearchToolbarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSearchToolbarItem {
    /// `AppKit.NSSearchToolbarItem.searchField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchField"))]
    pub fn search_field(&self) -> NsSearchField {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchToolbarItem.searchField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchField", set))]
    pub fn set_search_field(&self, value: &NsSearchField) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchToolbarItem.resignsFirstResponderWithCancel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "resignsFirstResponderWithCancel")
    )]
    pub fn resigns_first_responder_with_cancel(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchToolbarItem.resignsFirstResponderWithCancel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "resignsFirstResponderWithCancel", set)
    )]
    pub fn set_resigns_first_responder_with_cancel(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchToolbarItem.preferredWidthForSearchField`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredWidthForSearchField")
    )]
    pub fn preferred_width_for_search_field(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchToolbarItem.preferredWidthForSearchField`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredWidthForSearchField", set)
    )]
    pub fn set_preferred_width_for_search_field(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchToolbarItem.beginSearchInteraction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginSearchInteraction()"))]
    pub fn begin_search_interaction(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSearchToolbarItem.endSearchInteraction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endSearchInteraction()"))]
    pub fn end_search_interaction(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSearchToolbarItem.init(itemIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemIdentifier:)"))]
    pub fn with_item_identifier(
        main: MainThread,
        item_identifier: &NsToolbarItemIdentifier,
    ) -> NsSearchToolbarItem {
        let _ = item_identifier;
        main.never()
    }

    /// `AppKit.NSSearchToolbarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSearchToolbarItem {
        main.never()
    }
}
