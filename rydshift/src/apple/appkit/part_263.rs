// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPasteboard {
    /// `AppKit.NSPasteboard.general`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "general"))]
    pub fn general(platform: Platform) -> NsPasteboard {
        platform.never()
    }

    /// `AppKit.NSPasteboard.init(name:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:)"))]
    pub fn with_name(platform: Platform, name: &NsPasteboardName) -> NsPasteboard {
        let _ = name;
        platform.never()
    }

    /// `AppKit.NSPasteboard.withUniqueName()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "withUniqueName()"))]
    pub fn with_unique_name(platform: Platform) -> NsPasteboard {
        platform.never()
    }

    /// `AppKit.NSPasteboard.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsPasteboardName {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.changeCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "changeCount"))]
    pub fn change_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.releaseGlobally()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "releaseGlobally()"))]
    pub fn release_globally(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.prepareForNewContents(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "prepareForNewContents(with:)")
    )]
    pub fn prepare_for_new_contents(&self, options: &NsPasteboardContentsOptions) -> isize {
        let _ = options;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.clearContents()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clearContents()"))]
    pub fn clear_contents(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.pasteboardItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pasteboardItems"))]
    pub fn pasteboard_items(&self) -> Option<Vec<NsPasteboardItem>> {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_(&self, pasteboard_item: &NsPasteboardItem) -> isize {
        let _ = pasteboard_item;
        match self.absent {}
    }
}

impl NsPasteboard {
    /// `AppKit.NSPasteboard.canReadItem(withDataConformingToTypes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "canReadItem(withDataConformingToTypes:)")
    )]
    pub fn can_read_item(&self, types: &[&str]) -> bool {
        let _ = types;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.declareTypes(_:owner:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "declareTypes(_:owner:)"))]
    pub fn declare_types(
        &self,
        new_types: &[&NsPasteboardPasteboardType],
        new_owner: Option<&NsObject>,
    ) -> isize {
        let _ = (new_types, new_owner);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.addTypes(_:owner:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTypes(_:owner:)"))]
    pub fn add_types(
        &self,
        new_types: &[&NsPasteboardPasteboardType],
        new_owner: Option<&NsObject>,
    ) -> isize {
        let _ = (new_types, new_owner);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.types`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "types"))]
    pub fn types(&self) -> Option<Vec<NsPasteboardPasteboardType>> {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.availableType(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "availableType(from:)"))]
    pub fn available_type(
        &self,
        types: &[&NsPasteboardPasteboardType],
    ) -> Option<NsPasteboardPasteboardType> {
        let _ = types;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.setData(_:forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setData(_:forType:)"))]
    pub fn set_data(&self, data: Option<&[u8]>, data_type: &NsPasteboardPasteboardType) -> bool {
        let _ = (data, data_type);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.setPropertyList(_:forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setPropertyList(_:forType:)"))]
    pub fn set_property_list(
        &self,
        plist: &NsObject,
        data_type: &NsPasteboardPasteboardType,
    ) -> bool {
        let _ = (plist, data_type);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.setString(_:forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setString(_:forType:)"))]
    pub fn set_string(&self, string: &str, data_type: &NsPasteboardPasteboardType) -> bool {
        let _ = (string, data_type);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.data(forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(forType:)"))]
    pub fn data(&self, data_type: &NsPasteboardPasteboardType) -> Option<Vec<u8>> {
        let _ = data_type;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.string(forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(forType:)"))]
    pub fn string(&self, data_type: &NsPasteboardPasteboardType) -> Option<String> {
        let _ = data_type;
        match self.absent {}
    }
}
