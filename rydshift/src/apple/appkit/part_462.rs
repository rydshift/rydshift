// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextStorage {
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

    /// `AppKit.NSTextStorage.attributeRuns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributeRuns"))]
    pub fn attribute_runs(&self) -> Vec<NsTextStorage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.attributeRuns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributeRuns", set))]
    pub fn set_attribute_runs(&self, value: &[&NsTextStorage]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.paragraphs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphs"))]
    pub fn paragraphs(&self) -> Vec<NsTextStorage> {
        match self.absent {}
    }
}

impl NsTextStorage {
    /// Sets `AppKit.NSTextStorage.paragraphs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphs", set))]
    pub fn set_paragraphs(&self, value: &[&NsTextStorage]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.words`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "words"))]
    pub fn words(&self) -> Vec<NsTextStorage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.words`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "words", set))]
    pub fn set_words(&self, value: &[&NsTextStorage]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.characters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characters"))]
    pub fn characters(&self) -> Vec<NsTextStorage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.characters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characters", set))]
    pub fn set_characters(&self, value: &[&NsTextStorage]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<NsFont> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&NsFont>) {
        let _ = value;
        match self.absent {}
    }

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
