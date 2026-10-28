// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextStorageEditActions {
    /// `AppKit.NSTextStorageEditActions.editedAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "editedAttributes"))]
    pub fn edited_attributes(platform: Platform) -> NsTextStorageEditActions {
        platform.never()
    }

    /// `AppKit.NSTextStorageEditActions.editedCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "editedCharacters"))]
    pub fn edited_characters(platform: Platform) -> NsTextStorageEditActions {
        platform.never()
    }
}

/// `AppKit.NSTextTab`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextTab"))]
pub struct NsTextTab {
    pub(crate) absent: Absent,
}

impl Clone for NsTextTab {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextTab {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextTab> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextTab) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextTab {
    /// `AppKit.NSTextTab.columnTerminators(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "columnTerminators(for:)")
    )]
    pub fn column_terminators(platform: Platform, a_locale: Option<&Locale>) -> CharacterSet {
        let _ = a_locale;
        platform.never()
    }

    /// `AppKit.NSTextTab.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSTextTab.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextTab> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTextTab.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// `AppKit.NSTextTab.init(type:location:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:location:)"))]
    pub fn with_type_location(
        platform: Platform,
        type_: NsParagraphStyleTextTabType,
        loc: f64,
    ) -> NsTextTab {
        let _ = (type_, loc);
        platform.never()
    }

    /// `AppKit.NSTextTab.tabStopType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStopType"))]
    pub fn tab_stop_type(&self) -> NsParagraphStyleTextTabType {
        match self.absent {}
    }

    /// `AppKit.NSTextTab.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextTab {
        platform.never()
    }
}

/// `AppKit.NSTextTab.OptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTextTab.OptionKey")
)]
pub struct NsTextTabOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsTextTabOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextTabOptionKey {
    /// `AppKit.NSTextTab.OptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsTextTabOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSTextTab.OptionKey.columnTerminators`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "columnTerminators"))]
    pub fn column_terminators(platform: Platform) -> NsTextTabOptionKey {
        platform.never()
    }
}

/// `AppKit.NSTextTable`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextTable"))]
pub struct NsTextTable {
    pub(crate) absent: Absent,
}

impl Clone for NsTextTable {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextTable {
    /// The value as a `AppKit.NSTextBlock`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_block(&self) -> NsTextBlock {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextTable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextTable> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextTable) -> bool {
        let _ = other;
        match self.absent {}
    }
}
