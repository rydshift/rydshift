// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFilePromiseProvider {
    /// `AppKit.NSFilePromiseProvider.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType"))]
    pub fn file_type(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSFilePromiseProvider.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType", set))]
    pub fn set_file_type(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFilePromiseProvider.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFilePromiseProvider {
        platform.never()
    }

    /// `AppKit.NSFilePromiseProvider.writableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writableTypes(for:)"))]
    pub fn writable_types(&self, pasteboard: &NsPasteboard) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `AppKit.NSFilePromiseProvider.writingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writingOptions(forType:pasteboard:)")
    )]
    pub fn writing_options(
        &self,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardWritingOptions {
        let _ = (type_, pasteboard);
        match self.absent {}
    }
}

/// `AppKit.NSFilePromiseReceiver`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSFilePromiseReceiver"))]
pub struct NsFilePromiseReceiver {
    pub(crate) absent: Absent,
}

impl Clone for NsFilePromiseReceiver {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFilePromiseReceiver {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFilePromiseReceiver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFilePromiseReceiver> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFilePromiseReceiver) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSFindPanelAction"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsFindPanelAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "showFindPanel"))]
    ShowFindPanel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "next"))]
    Next,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "previous"))]
    Previous,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "replaceAll"))]
    ReplaceAll,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "replace"))]
    Replace,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "replaceAndFind"))]
    ReplaceAndFind,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "setFindString"))]
    SetFindString,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "replaceAllInSelection"))]
    ReplaceAllInSelection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectAll"))]
    SelectAll,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectAllInSelection"))]
    SelectAllInSelection,
}

/// `AppKit.NSFindPanelSubstringMatchType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSFindPanelSubstringMatchType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsFindPanelSubstringMatchType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "contains"))]
    Contains,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "startsWith"))]
    StartsWith,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fullWord"))]
    FullWord,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "endsWith"))]
    EndsWith,
}

/// `AppKit.NSFocusRingPlacement`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSFocusRingPlacement"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsFocusRingPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "only"))]
    Only,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "below"))]
    Below,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "above"))]
    Above,
}

/// `AppKit.NSFocusRingType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSFocusRingType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsFocusRingType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "exterior"))]
    Exterior,
}
