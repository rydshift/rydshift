// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextStorage {
    /// `AppKit.NSTextStorage.foregroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "foregroundColor"))]
    pub fn foreground_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.foregroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "foregroundColor", set))]
    pub fn set_foreground_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.layoutManagers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManagers"))]
    pub fn layout_managers(&self) -> Vec<NsLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.addLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLayoutManager(_:)"))]
    pub fn add_layout_manager(&self, a_layout_manager: &NsLayoutManager) {
        let _ = a_layout_manager;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.removeLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeLayoutManager(_:)"))]
    pub fn remove_layout_manager(&self, a_layout_manager: &NsLayoutManager) {
        let _ = a_layout_manager;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.editedMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editedMask"))]
    pub fn edited_mask(&self) -> NsTextStorageEditActions {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.editedRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editedRange"))]
    pub fn edited_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.changeInLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "changeInLength"))]
    pub fn change_in_length(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTextStorageDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTextStorageDelegate>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTextStorage {
    /// `AppKit.NSTextStorage.edited(_:range:changeInLength:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "edited(_:range:changeInLength:)")
    )]
    pub fn edited(
        &self,
        edited_mask: NsTextStorageEditActions,
        edited_range: NsRange,
        delta: isize,
    ) {
        let _ = (edited_mask, edited_range, delta);
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.processEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "processEditing()"))]
    pub fn process_editing(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.fixesAttributesLazily`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fixesAttributesLazily"))]
    pub fn fixes_attributes_lazily(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.invalidateAttributes(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateAttributes(in:)"))]
    pub fn invalidate_attributes(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.ensureAttributesAreFixed(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureAttributesAreFixed(in:)")
    )]
    pub fn ensure_attributes_are_fixed(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.textStorageObserver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorageObserver"))]
    pub fn text_storage_observer(&self) -> Option<AnyNsTextStorageObserving> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.textStorageObserver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorageObserver", set))]
    pub fn set_text_storage_observer(&self, value: Option<&AnyNsTextStorageObserving>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.willProcessEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willProcessEditingNotification")
    )]
    pub fn will_process_editing_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSTextStorage.didProcessEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didProcessEditingNotification")
    )]
    pub fn did_process_editing_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSTextStorage.init(attachment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attachment:)"))]
    pub fn with_attachment(platform: Platform, attachment: &NsTextAttachment) -> NsTextStorage {
        let _ = attachment;
        platform.never()
    }
}

impl NsTextStorage {
    /// `AppKit.NSTextStorage.init(contentsOf:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:options:baseURL:)", throws)
    )]
    pub fn with_contents_of_options_base_url(
        platform: Platform,
        url: &Url,
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<NsTextStorage, Error> {
        let _ = (url, options, base_url);
        platform.never()
    }

    /// `AppKit.NSTextStorage.init(markdown:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(markdown:options:baseURL:)", throws)
    )]
    pub fn with_markdown_options_base_url(
        platform: Platform,
        markdown: &[u8],
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<NsTextStorage, Error> {
        let _ = (markdown, options, base_url);
        platform.never()
    }

    /// `AppKit.NSTextStorage.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_attributed_string(platform: Platform, attr_str: &AttributedString) -> NsTextStorage {
        let _ = attr_str;
        platform.never()
    }

    /// `AppKit.NSTextStorage.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextStorage> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTextStorage.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, str: &str) -> NsTextStorage {
        let _ = str;
        platform.never()
    }

    /// `AppKit.NSTextStorage.init(attributedString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attributedString:)"))]
    pub fn with_attributed_string(
        platform: Platform,
        attr_str: &NsAttributedString,
    ) -> NsTextStorage {
        let _ = attr_str;
        platform.never()
    }

    /// `AppKit.NSTextStorage.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextStorage {
        platform.never()
    }
}
