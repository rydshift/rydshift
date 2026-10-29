// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextContentManager {
    /// `AppKit.NSTextContentManager.hasEditingTransaction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasEditingTransaction"))]
    pub fn has_editing_transaction(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.performEditingTransaction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performEditingTransaction(_:)", callback = "during")
    )]
    pub fn perform_editing_transaction(&self, transaction: Box<dyn FnMut()>) {
        let _ = transaction;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.recordEditAction(in:newTextRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "recordEditAction(in:newTextRange:)")
    )]
    pub fn record_edit_action(
        &self,
        original_text_range: &NsTextRange,
        new_text_range: &NsTextRange,
    ) {
        let _ = (original_text_range, new_text_range);
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.automaticallySynchronizesTextLayoutManagers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesTextLayoutManagers")
    )]
    pub fn automatically_synchronizes_text_layout_managers(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContentManager.automaticallySynchronizesTextLayoutManagers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesTextLayoutManagers", set)
    )]
    pub fn set_automatically_synchronizes_text_layout_managers(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.automaticallySynchronizesToBackingStore`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesToBackingStore")
    )]
    pub fn automatically_synchronizes_to_backing_store(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContentManager.automaticallySynchronizesToBackingStore`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesToBackingStore", set)
    )]
    pub fn set_automatically_synchronizes_to_backing_store(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.documentRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentRange"))]
    pub fn document_range(&self) -> NsTextRange {
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.enumerateTextElements(from:options:using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "enumerateTextElements(from:options:using:)",
            callback = "during"
        )
    )]
    pub fn enumerate_text_elements(
        &self,
        text_location: Option<&AnyNsTextLocation>,
        options: NsTextContentManagerEnumerationOptions,
        block: Box<dyn FnMut(NsTextElement) -> bool>,
    ) -> Option<AnyNsTextLocation> {
        let _ = (text_location, options, block);
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.replaceContents(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceContents(in:with:)"))]
    pub fn replace_contents(&self, range: &NsTextRange, text_elements: Option<&[&NsTextElement]>) {
        let _ = (range, text_elements);
        match self.absent {}
    }
}

impl NsTextContentManager {
    /// `AppKit.NSTextContentManager.location(_:offsetBy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(_:offsetBy:)"))]
    pub fn location(
        &self,
        location: &AnyNsTextLocation,
        offset: isize,
    ) -> Option<AnyNsTextLocation> {
        let _ = (location, offset);
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.offset(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "offset(from:to:)"))]
    pub fn offset(&self, from: &AnyNsTextLocation, to: &AnyNsTextLocation) -> isize {
        let _ = (from, to);
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.adjustedRange(from:forEditingTextSelection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "adjustedRange(from:forEditingTextSelection:)")
    )]
    pub fn adjusted_range(
        &self,
        text_range: &NsTextRange,
        for_editing_text_selection: bool,
    ) -> Option<NsTextRange> {
        let _ = (text_range, for_editing_text_selection);
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `any AppKit.NSTextContentManagerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextContentManagerDelegate")
)]
pub struct AnyNsTextContentManagerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextContentManagerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextContentManagerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextContentManagerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTextContentManagerDelegate {
    /// An object that conforms to `AppKit.NSTextContentManagerDelegate` by `value`'s impl of `NsTextContentManagerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextContentManagerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsTextContentManagerDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTextContentManagerDelegate`, which a type conforms to through an adapter: `AnyNsTextContentManagerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSTextContentManagerDelegate")
)]
pub trait NsTextContentManagerDelegate: Sized + 'static {}

/// `AppKit.NSTextContentManager.EnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextContentManager.EnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextContentManagerEnumerationOptions(pub usize);

impl std::ops::BitOr for NsTextContentManagerEnumerationOptions {
    type Output = NsTextContentManagerEnumerationOptions;

    fn bitor(
        self,
        other: NsTextContentManagerEnumerationOptions,
    ) -> NsTextContentManagerEnumerationOptions {
        NsTextContentManagerEnumerationOptions(self.0 | other.0)
    }
}

impl NsTextContentManagerEnumerationOptions {
    /// `AppKit.NSTextContentManager.EnumerationOptions.reverse`.
    pub const REVERSE: NsTextContentManagerEnumerationOptions =
        NsTextContentManagerEnumerationOptions(1);
}
