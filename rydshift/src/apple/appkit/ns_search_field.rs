// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSSearchField`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSearchField", main_actor)
)]
pub struct NsSearchField {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSearchField {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSearchField {
    /// The value as a `AppKit.NSTextField`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field(&self) -> NsTextField {
        match self.absent {}
    }

    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSSearchField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSearchField> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSearchField) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSearchField {
    /// `AppKit.NSSearchField.recentsTitleMenuItemTag`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "recentsTitleMenuItemTag")
    )]
    pub fn recents_title_menu_item_tag(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSSearchField.recentsMenuItemTag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "recentsMenuItemTag"))]
    pub fn recents_menu_item_tag(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSSearchField.clearRecentsMenuItemTag`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "clearRecentsMenuItemTag")
    )]
    pub fn clear_recents_menu_item_tag(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSSearchField.noRecentsMenuItemTag`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "noRecentsMenuItemTag")
    )]
    pub fn no_recents_menu_item_tag(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSSearchField.searchTextBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchTextBounds"))]
    pub fn search_text_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSSearchField.searchButtonBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchButtonBounds"))]
    pub fn search_button_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSSearchField.cancelButtonBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cancelButtonBounds"))]
    pub fn cancel_button_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSSearchField.recentSearches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "recentSearches"))]
    pub fn recent_searches(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchField.recentSearches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "recentSearches", set))]
    pub fn set_recent_searches(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchField.searchMenuTemplate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchMenuTemplate"))]
    pub fn search_menu_template(&self) -> Option<NsMenu> {
        match self.absent {}
    }
}

impl NsSearchField {
    /// Sets `AppKit.NSSearchField.searchMenuTemplate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchMenuTemplate", set))]
    pub fn set_search_menu_template(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchField.sendsWholeSearchString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sendsWholeSearchString"))]
    pub fn sends_whole_search_string(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchField.sendsWholeSearchString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sendsWholeSearchString", set)
    )]
    pub fn set_sends_whole_search_string(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchField.maximumRecents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumRecents"))]
    pub fn maximum_recents(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchField.maximumRecents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumRecents", set))]
    pub fn set_maximum_recents(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchField.sendsSearchStringImmediately`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sendsSearchStringImmediately")
    )]
    pub fn sends_search_string_immediately(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchField.sendsSearchStringImmediately`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sendsSearchStringImmediately", set)
    )]
    pub fn set_sends_search_string_immediately(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchField.init(labelWithString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(labelWithString:)"))]
    pub fn with_label_with_string(main: MainThread, string_value: &str) -> NsSearchField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSSearchField.init(wrappingLabelWithString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(wrappingLabelWithString:)")
    )]
    pub fn with_wrapping_label_with_string(main: MainThread, string_value: &str) -> NsSearchField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSSearchField.init(labelWithAttributedString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(labelWithAttributedString:)")
    )]
    pub fn with_label_with_attributed_string(
        main: MainThread,
        attributed_string_value: &NsAttributedString,
    ) -> NsSearchField {
        let _ = attributed_string_value;
        main.never()
    }
}
