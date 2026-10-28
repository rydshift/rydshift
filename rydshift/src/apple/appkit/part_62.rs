// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsArrayController {
    /// `AppKit.NSArrayController.canSelectPrevious`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canSelectPrevious"))]
    pub fn can_select_previous(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.addObject(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addObject(_:)"))]
    pub fn add_object(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.add(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "add(contentsOf:)"))]
    pub fn add_(&self, objects: &[&NsObject]) {
        let _ = objects;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.insert(_:atArrangedObjectIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insert(_:atArrangedObjectIndex:)")
    )]
    pub fn insert_at_arranged_object_index(&self, object: &NsObject, index: isize) {
        let _ = (object, index);
        match self.absent {}
    }

    /// `AppKit.NSArrayController.insert(contentsOf:atArrangedObjectIndexes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insert(contentsOf:atArrangedObjectIndexes:)")
    )]
    pub fn insert_contents_of_at_arranged_object_indexes(
        &self,
        objects: &[&NsObject],
        indexes: &IndexSet,
    ) {
        let _ = (objects, indexes);
        match self.absent {}
    }

    /// `AppKit.NSArrayController.remove(atArrangedObjectIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "remove(atArrangedObjectIndex:)")
    )]
    pub fn remove_at_arranged_object_index(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.remove(atArrangedObjectIndexes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "remove(atArrangedObjectIndexes:)")
    )]
    pub fn remove_at_arranged_object_indexes(&self, indexes: &IndexSet) {
        let _ = indexes;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.removeObject(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(_:)"))]
    pub fn remove_object(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.remove(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(contentsOf:)"))]
    pub fn remove_contents_of(&self, objects: &[&NsObject]) {
        let _ = objects;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.init(content:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(content:)"))]
    pub fn with_content(platform: Platform, content: Option<&NsObject>) -> NsArrayController {
        let _ = content;
        platform.never()
    }
}

impl NsArrayController {
    /// `AppKit.NSArrayController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsArrayController> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSArrayController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsArrayController {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.DocumentAttributeKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.DocumentAttributeKey")
)]
pub struct NsAttributedStringDocumentAttributeKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringDocumentAttributeKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringDocumentAttributeKey {
    /// `AppKit.NSAttributedString.DocumentAttributeKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "AppKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringDocumentAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringDocumentAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.documentType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "documentType", module = "AppKit")
    )]
    pub fn document_type(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.characterEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "characterEncoding", module = "AppKit")
    )]
    pub fn character_encoding(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.defaultAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultAttributes", module = "AppKit")
    )]
    pub fn default_attributes(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.paperSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "paperSize", module = "AppKit")
    )]
    pub fn paper_size(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.viewSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "viewSize", module = "AppKit")
    )]
    pub fn view_size(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.viewZoom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "viewZoom", module = "AppKit")
    )]
    pub fn view_zoom(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.viewMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "viewMode", module = "AppKit")
    )]
    pub fn view_mode(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.defaultFontExcluded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultFontExcluded", module = "AppKit")
    )]
    pub fn default_font_excluded(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }
}
