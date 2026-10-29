// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPersistentDocument {
    /// `AppKit.NSPersistentDocument.persistentStoreType(forFileType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "persistentStoreType(forFileType:)")
    )]
    pub fn persistent_store_type(&self, file_type: &str) -> String {
        let _ = file_type;
        match self.absent {}
    }

    /// `AppKit.NSPersistentDocument.write(to:ofType:for:originalContentsURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "write(to:ofType:for:originalContentsURL:)",
            throws,
            nonisolated
        )
    )]
    pub fn write(
        &self,
        absolute_url: &Url,
        type_name: &str,
        save_operation: NsDocumentSaveOperationType,
        absolute_original_contents_url: Option<&Url>,
    ) -> Result<(), Error> {
        let _ = (
            absolute_url,
            type_name,
            save_operation,
            absolute_original_contents_url,
        );
        match self.absent {}
    }

    /// `AppKit.NSPersistentDocument.read(from:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "read(from:ofType:)", throws, nonisolated)
    )]
    pub fn read(&self, absolute_url: &Url, type_name: &str) -> Result<(), Error> {
        let _ = (absolute_url, type_name);
        match self.absent {}
    }

    /// `AppKit.NSPersistentDocument.revert(toContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "revert(toContentsOf:ofType:)", throws)
    )]
    pub fn revert(&self, in_absolute_url: &Url, in_type_name: &str) -> Result<(), Error> {
        let _ = (in_absolute_url, in_type_name);
        match self.absent {}
    }

    /// `AppKit.NSPersistentDocument.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPersistentDocument {
        main.never()
    }

    /// `AppKit.NSPersistentDocument.init(type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:)", throws))]
    pub fn with_type(main: MainThread, type_name: &str) -> Result<NsPersistentDocument, Error> {
        let _ = type_name;
        main.never()
    }

    /// `AppKit.NSPersistentDocument.init(contentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:ofType:)", throws)
    )]
    pub fn with_contents_of_of_type(
        main: MainThread,
        url: &Url,
        type_name: &str,
    ) -> Result<NsPersistentDocument, Error> {
        let _ = (url, type_name);
        main.never()
    }

    /// `AppKit.NSPersistentDocument.init(for:withContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(for:withContentsOf:ofType:)", throws)
    )]
    pub fn with_for_with_contents_of_of_type(
        main: MainThread,
        url_or_nil: Option<&Url>,
        contents_url: &Url,
        type_name: &str,
    ) -> Result<NsPersistentDocument, Error> {
        let _ = (url_or_nil, contents_url, type_name);
        main.never()
    }
}

/// `AppKit.NSPickerTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPickerTouchBarItem", main_actor)
)]
pub struct NsPickerTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPickerTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPickerTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPickerTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPickerTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPickerTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPickerTouchBarItem {
    /// `AppKit.NSPickerTouchBarItem.controlRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlRepresentation"))]
    pub fn control_representation(&self) -> NsPickerTouchBarItemControlRepresentation {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.controlRepresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "controlRepresentation", set)
    )]
    pub fn set_control_representation(&self, value: NsPickerTouchBarItemControlRepresentation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.collapsedRepresentationLabel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationLabel")
    )]
    pub fn collapsed_representation_label(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.collapsedRepresentationLabel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationLabel", set)
    )]
    pub fn set_collapsed_representation_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.collapsedRepresentationImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationImage")
    )]
    pub fn collapsed_representation_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.collapsedRepresentationImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationImage", set)
    )]
    pub fn set_collapsed_representation_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex"))]
    pub fn selected_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex", set))]
    pub fn set_selected_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.selectionColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionColor"))]
    pub fn selection_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.selectionColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionColor", set))]
    pub fn set_selection_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }
}
