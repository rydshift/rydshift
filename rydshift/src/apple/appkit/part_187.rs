// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFilePromiseReceiver {
    /// `AppKit.NSFilePromiseReceiver.readableDraggedTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readableDraggedTypes")
    )]
    pub fn readable_dragged_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSFilePromiseReceiver.fileTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileTypes"))]
    pub fn file_types(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSFilePromiseReceiver.fileNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileNames"))]
    pub fn file_names(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSFilePromiseReceiver.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<NsFilePromiseReceiver> {
        let _ = (property_list, type_);
        platform.never()
    }

    /// `AppKit.NSFilePromiseReceiver.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFilePromiseReceiver {
        platform.never()
    }

    /// `AppKit.NSFilePromiseReceiver.readableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "readableTypes(for:)"))]
    pub fn readable_types(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSFilePromiseReceiver.readingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "readingOptions(forType:pasteboard:)")
    )]
    pub fn reading_options(
        platform: Platform,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardReadingOptions {
        let _ = (type_, pasteboard);
        platform.never()
    }
}

/// `AppKit.NSFindPanelAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSFindPanelAction"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFindPanelAction(pub usize);

impl NsFindPanelAction {
    /// `AppKit.NSFindPanelAction.showFindPanel`.
    pub const SHOW_FIND_PANEL: NsFindPanelAction = NsFindPanelAction(1);

    /// `AppKit.NSFindPanelAction.next`.
    pub const NEXT: NsFindPanelAction = NsFindPanelAction(2);

    /// `AppKit.NSFindPanelAction.previous`.
    pub const PREVIOUS: NsFindPanelAction = NsFindPanelAction(3);

    /// `AppKit.NSFindPanelAction.replaceAll`.
    pub const REPLACE_ALL: NsFindPanelAction = NsFindPanelAction(4);

    /// `AppKit.NSFindPanelAction.replace`.
    pub const REPLACE: NsFindPanelAction = NsFindPanelAction(5);

    /// `AppKit.NSFindPanelAction.replaceAndFind`.
    pub const REPLACE_AND_FIND: NsFindPanelAction = NsFindPanelAction(6);

    /// `AppKit.NSFindPanelAction.setFindString`.
    pub const SET_FIND_STRING: NsFindPanelAction = NsFindPanelAction(7);

    /// `AppKit.NSFindPanelAction.replaceAllInSelection`.
    pub const REPLACE_ALL_IN_SELECTION: NsFindPanelAction = NsFindPanelAction(8);

    /// `AppKit.NSFindPanelAction.selectAll`.
    pub const SELECT_ALL: NsFindPanelAction = NsFindPanelAction(9);

    /// `AppKit.NSFindPanelAction.selectAllInSelection`.
    pub const SELECT_ALL_IN_SELECTION: NsFindPanelAction = NsFindPanelAction(10);
}

/// `AppKit.NSFindPanelSubstringMatchType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSFindPanelSubstringMatchType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFindPanelSubstringMatchType(pub usize);

impl NsFindPanelSubstringMatchType {
    /// `AppKit.NSFindPanelSubstringMatchType.contains`.
    pub const CONTAINS: NsFindPanelSubstringMatchType = NsFindPanelSubstringMatchType(0);

    /// `AppKit.NSFindPanelSubstringMatchType.startsWith`.
    pub const STARTS_WITH: NsFindPanelSubstringMatchType = NsFindPanelSubstringMatchType(1);

    /// `AppKit.NSFindPanelSubstringMatchType.fullWord`.
    pub const FULL_WORD: NsFindPanelSubstringMatchType = NsFindPanelSubstringMatchType(2);

    /// `AppKit.NSFindPanelSubstringMatchType.endsWith`.
    pub const ENDS_WITH: NsFindPanelSubstringMatchType = NsFindPanelSubstringMatchType(3);
}

/// `AppKit.NSFocusRingPlacement`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSFocusRingPlacement"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFocusRingPlacement(pub usize);

impl NsFocusRingPlacement {
    /// `AppKit.NSFocusRingPlacement.only`.
    pub const ONLY: NsFocusRingPlacement = NsFocusRingPlacement(0);

    /// `AppKit.NSFocusRingPlacement.below`.
    pub const BELOW: NsFocusRingPlacement = NsFocusRingPlacement(1);

    /// `AppKit.NSFocusRingPlacement.above`.
    pub const ABOVE: NsFocusRingPlacement = NsFocusRingPlacement(2);
}

/// `AppKit.NSFocusRingType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSFocusRingType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFocusRingType(pub usize);

impl NsFocusRingType {
    /// `AppKit.NSFocusRingType.default`.
    pub const DEFAULT: NsFocusRingType = NsFocusRingType(0);

    /// `AppKit.NSFocusRingType.none`.
    pub const NONE: NsFocusRingType = NsFocusRingType(1);

    /// `AppKit.NSFocusRingType.exterior`.
    pub const EXTERIOR: NsFocusRingType = NsFocusRingType(2);
}

/// `AppKit.NSFont`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSFont"))]
pub struct NsFont {
    pub(crate) absent: Absent,
}

impl Clone for NsFont {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFont {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFont> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFont) -> bool {
        let _ = other;
        match self.absent {}
    }
}
