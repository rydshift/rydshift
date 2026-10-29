// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSSearchFieldCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSearchFieldCell", main_actor)
)]
pub struct NsSearchFieldCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSearchFieldCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSearchFieldCell {
    /// The value as a `AppKit.NSTextFieldCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field_cell(&self) -> NsTextFieldCell {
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

    /// The value, where `object` is a `AppKit.NSSearchFieldCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSearchFieldCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSearchFieldCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSearchFieldCell {
    /// `AppKit.NSSearchFieldCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsSearchFieldCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSSearchFieldCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsSearchFieldCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSearchFieldCell.searchButtonCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchButtonCell"))]
    pub fn search_button_cell(&self) -> Option<NsButtonCell> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchFieldCell.searchButtonCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchButtonCell", set))]
    pub fn set_search_button_cell(&self, value: Option<&NsButtonCell>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.cancelButtonCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cancelButtonCell"))]
    pub fn cancel_button_cell(&self) -> Option<NsButtonCell> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchFieldCell.cancelButtonCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cancelButtonCell", set))]
    pub fn set_cancel_button_cell(&self, value: Option<&NsButtonCell>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.resetSearchButtonCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetSearchButtonCell()"))]
    pub fn reset_search_button_cell(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.resetCancelButtonCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetCancelButtonCell()"))]
    pub fn reset_cancel_button_cell(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.searchTextRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "searchTextRect(forBounds:)"))]
    pub fn search_text_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSSearchFieldCell.searchButtonRect(forBounds:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "searchButtonRect(forBounds:)")
    )]
    pub fn search_button_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }
}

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
