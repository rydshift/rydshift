// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsToolbarDisplayMode {
    /// `AppKit.NSToolbar.DisplayMode.default`.
    pub const DEFAULT: NsToolbarDisplayMode = NsToolbarDisplayMode(0);

    /// `AppKit.NSToolbar.DisplayMode.iconAndLabel`.
    pub const ICON_AND_LABEL: NsToolbarDisplayMode = NsToolbarDisplayMode(1);

    /// `AppKit.NSToolbar.DisplayMode.iconOnly`.
    pub const ICON_ONLY: NsToolbarDisplayMode = NsToolbarDisplayMode(2);

    /// `AppKit.NSToolbar.DisplayMode.labelOnly`.
    pub const LABEL_ONLY: NsToolbarDisplayMode = NsToolbarDisplayMode(3);
}

/// `AppKit.NSToolbarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSToolbarItem", main_actor)
)]
pub struct NsToolbarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsToolbarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsToolbarItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSToolbarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsToolbarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsToolbarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsToolbarItem {
    /// `AppKit.NSToolbarItem.init(itemIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemIdentifier:)"))]
    pub fn with_item_identifier(
        main: MainThread,
        item_identifier: &NsToolbarItemIdentifier,
    ) -> NsToolbarItem {
        let _ = item_identifier;
        main.never()
    }

    /// `AppKit.NSToolbarItem.itemIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemIdentifier"))]
    pub fn item_identifier(&self) -> NsToolbarItemIdentifier {
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.toolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbar"))]
    pub fn toolbar(&self) -> Option<NsToolbar> {
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label", set))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.paletteLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paletteLabel"))]
    pub fn palette_label(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.paletteLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paletteLabel", set))]
    pub fn set_palette_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip"))]
    pub fn tool_tip(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip", set))]
    pub fn set_tool_tip(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.menuFormRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuFormRepresentation"))]
    pub fn menu_form_representation(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }
}

impl NsToolbarItem {
    /// Sets `AppKit.NSToolbarItem.menuFormRepresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "menuFormRepresentation", set)
    )]
    pub fn set_menu_form_representation(&self, value: Option<&NsMenuItem>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag"))]
    pub fn tag(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag", set))]
    pub fn set_tag(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered"))]
    pub fn is_bordered(&self) -> bool {
        match self.absent {}
    }
}
