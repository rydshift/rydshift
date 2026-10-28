// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextStorage {
    /// `UIKit.NSTextStorage.fixesAttributesLazily`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fixesAttributesLazily"))]
    pub fn fixes_attributes_lazily(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.invalidateAttributes(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateAttributes(in:)"))]
    pub fn invalidate_attributes(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.ensureAttributesAreFixed(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureAttributesAreFixed(in:)")
    )]
    pub fn ensure_attributes_are_fixed(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.textStorageObserver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorageObserver"))]
    pub fn text_storage_observer(&self) -> Option<AnyNsTextStorageObserving> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextStorage.textStorageObserver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorageObserver", set))]
    pub fn set_text_storage_observer(&self, value: Option<&AnyNsTextStorageObserving>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.willProcessEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willProcessEditingNotification")
    )]
    pub fn will_process_editing_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.NSTextStorage.didProcessEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didProcessEditingNotification")
    )]
    pub fn did_process_editing_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.NSTextStorage.init(contentsOf:options:baseURL:)`.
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

    /// `UIKit.NSTextStorage.init(markdown:options:baseURL:)`.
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

    /// `UIKit.NSTextStorage.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_attributed_string(platform: Platform, attr_str: &AttributedString) -> NsTextStorage {
        let _ = attr_str;
        platform.never()
    }
}

impl NsTextStorage {
    /// `UIKit.NSTextStorage.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextStorage> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextStorage.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, str: &str) -> NsTextStorage {
        let _ = str;
        platform.never()
    }

    /// `UIKit.NSTextStorage.init(attributedString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attributedString:)"))]
    pub fn with_attributed_string(
        platform: Platform,
        attr_str: &NsAttributedString,
    ) -> NsTextStorage {
        let _ = attr_str;
        platform.never()
    }

    /// `UIKit.NSTextStorage.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextStorage {
        platform.never()
    }
}

/// `any UIKit.NSTextStorageDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSTextStorageDelegate")
)]
pub struct AnyNsTextStorageDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextStorageDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextStorageDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextStorageDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTextStorageDelegate {
    /// An object that conforms to `UIKit.NSTextStorageDelegate` by `value`'s impl of `NsTextStorageDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextStorageDelegate>(main: MainThread, value: T) -> AnyNsTextStorageDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.NSTextStorageDelegate`, which a type conforms to through an adapter: `AnyNsTextStorageDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.NSTextStorageDelegate")
)]
pub trait NsTextStorageDelegate: Sized + 'static {}

/// `UIKit.NSTextStorage.EditActions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextStorage.EditActions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextStorageEditActions(pub usize);

impl std::ops::BitOr for NsTextStorageEditActions {
    type Output = NsTextStorageEditActions;

    fn bitor(self, other: NsTextStorageEditActions) -> NsTextStorageEditActions {
        NsTextStorageEditActions(self.0 | other.0)
    }
}

impl NsTextStorageEditActions {
    /// `UIKit.NSTextStorage.EditActions.editedAttributes`.
    pub const EDITED_ATTRIBUTES: NsTextStorageEditActions = NsTextStorageEditActions(1);

    /// `UIKit.NSTextStorage.EditActions.editedCharacters`.
    pub const EDITED_CHARACTERS: NsTextStorageEditActions = NsTextStorageEditActions(2);
}

/// `any UIKit.NSTextStorageObserving`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSTextStorageObserving")
)]
pub struct AnyNsTextStorageObserving {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextStorageObserving {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextStorageObserving {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextStorageObserving) -> bool {
        let _ = other;
        match self.absent {}
    }
}
