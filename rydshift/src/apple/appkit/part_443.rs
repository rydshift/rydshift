// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsToolbarItem {
    /// Sets `AppKit.NSToolbarItem.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered", set))]
    pub fn set_is_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.backgroundTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundTintColor", available = "macOS 26.0")
    )]
    pub fn background_tint_color(&self, since: SinceMacos26_0) -> Option<NsColor> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.backgroundTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundTintColor", set, available = "macOS 26.0")
    )]
    pub fn set_background_tint_color(&self, since: SinceMacos26_0, value: Option<&NsColor>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.isNavigational`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isNavigational"))]
    pub fn is_navigational(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.isNavigational`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isNavigational", set))]
    pub fn set_is_navigational(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible"))]
    pub fn is_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
