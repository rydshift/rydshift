// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `AppKit.NSSecureTextField`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSecureTextField", main_actor)
)]
pub struct NsSecureTextField {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSecureTextField {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSecureTextField {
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

    /// The value, where `object` is a `AppKit.NSSecureTextField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSecureTextField> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSecureTextField) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSecureTextField {
    /// `AppKit.NSSecureTextField.init(labelWithString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(labelWithString:)"))]
    pub fn with_label_with_string(main: MainThread, string_value: &str) -> NsSecureTextField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSSecureTextField.init(wrappingLabelWithString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(wrappingLabelWithString:)")
    )]
    pub fn with_wrapping_label_with_string(
        main: MainThread,
        string_value: &str,
    ) -> NsSecureTextField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSSecureTextField.init(labelWithAttributedString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(labelWithAttributedString:)")
    )]
    pub fn with_label_with_attributed_string(
        main: MainThread,
        attributed_string_value: &NsAttributedString,
    ) -> NsSecureTextField {
        let _ = attributed_string_value;
        main.never()
    }

    /// `AppKit.NSSecureTextField.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(main: MainThread, string_value: &str) -> NsSecureTextField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSSecureTextField.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsSecureTextField {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSSecureTextField.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSecureTextField> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSecureTextField.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSecureTextField {
        main.never()
    }
}
