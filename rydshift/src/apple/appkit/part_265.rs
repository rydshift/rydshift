// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSearchField {
    /// `AppKit.NSSearchField.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(main: MainThread, string_value: &str) -> NsSearchField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSSearchField.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsSearchField {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSSearchField.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSearchField> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSearchField.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSearchField {
        main.never()
    }
}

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
