// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsOpenPanel {
    /// `AppKit.NSOpenPanel.urls`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "urls"))]
    pub fn urls(&self) -> Vec<Url> {
        match self.absent {}
    }

    /// `AppKit.NSOpenPanel.resolvesAliases`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resolvesAliases"))]
    pub fn resolves_aliases(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSOpenPanel.resolvesAliases`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resolvesAliases", set))]
    pub fn set_resolves_aliases(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOpenPanel.canChooseDirectories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canChooseDirectories"))]
    pub fn can_choose_directories(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSOpenPanel.canChooseDirectories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canChooseDirectories", set))]
    pub fn set_can_choose_directories(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOpenPanel.allowsMultipleSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMultipleSelection"))]
    pub fn allows_multiple_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSOpenPanel.allowsMultipleSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelection", set)
    )]
    pub fn set_allows_multiple_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOpenPanel.canChooseFiles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canChooseFiles"))]
    pub fn can_choose_files(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSOpenPanel.canChooseFiles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canChooseFiles", set))]
    pub fn set_can_choose_files(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOpenPanel.canResolveUbiquitousConflicts`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canResolveUbiquitousConflicts")
    )]
    pub fn can_resolve_ubiquitous_conflicts(&self) -> bool {
        match self.absent {}
    }
}

impl NsOpenPanel {
    /// Sets `AppKit.NSOpenPanel.canResolveUbiquitousConflicts`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canResolveUbiquitousConflicts", set)
    )]
    pub fn set_can_resolve_ubiquitous_conflicts(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOpenPanel.canDownloadUbiquitousContents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canDownloadUbiquitousContents")
    )]
    pub fn can_download_ubiquitous_contents(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSOpenPanel.canDownloadUbiquitousContents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canDownloadUbiquitousContents", set)
    )]
    pub fn set_can_download_ubiquitous_contents(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOpenPanel.isAccessoryViewDisclosed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAccessoryViewDisclosed"))]
    pub fn is_accessory_view_disclosed(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSOpenPanel.isAccessoryViewDisclosed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAccessoryViewDisclosed", set)
    )]
    pub fn set_is_accessory_view_disclosed(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOpenPanel.init(contentRect:styleMask:backing:defer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentRect:styleMask:backing:defer:)")
    )]
    pub fn with_content_rect_style_mask_backing_defer(
        main: MainThread,
        content_rect: CgRect,
        style: &NsWindowStyleMask,
        backing_store_type: NsWindowBackingStoreType,
        flag: bool,
    ) -> NsOpenPanel {
        let _ = (content_rect, style, backing_store_type, flag);
        main.never()
    }

    /// `AppKit.NSOpenPanel.init(contentRect:styleMask:backing:defer:screen:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentRect:styleMask:backing:defer:screen:)")
    )]
    pub fn with_content_rect_style_mask_backing_defer_screen(
        main: MainThread,
        content_rect: CgRect,
        style: &NsWindowStyleMask,
        backing_store_type: NsWindowBackingStoreType,
        flag: bool,
        screen: Option<&NsScreen>,
    ) -> NsOpenPanel {
        let _ = (content_rect, style, backing_store_type, flag, screen);
        main.never()
    }

    /// `AppKit.NSOpenPanel.init(contentViewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentViewController:)"))]
    pub fn with_content_view_controller(
        main: MainThread,
        content_view_controller: &NsViewController,
    ) -> NsOpenPanel {
        let _ = content_view_controller;
        main.never()
    }

    /// `AppKit.NSOpenPanel.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsOpenPanel {
        main.never()
    }
}

/// `AppKit.NSOutlineView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSOutlineView", main_actor)
)]
pub struct NsOutlineView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsOutlineView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsOutlineView {
    /// The value as a `AppKit.NSTableView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_table_view(&self) -> NsTableView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSOutlineView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsOutlineView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsOutlineView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
