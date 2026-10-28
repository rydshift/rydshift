// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
    /// `UIKit.NSLayoutManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLayoutManager {
        platform.never()
    }

    /// `UIKit.NSLayoutManager.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsLayoutManager> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSLayoutManager.textStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorage"))]
    pub fn text_storage(&self) -> Option<NsTextStorage> {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.textStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorage", set))]
    pub fn set_text_storage(&self, value: Option<&NsTextStorage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.textContainers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainers"))]
    pub fn text_containers(&self) -> Vec<NsTextContainer> {
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.addTextContainer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTextContainer(_:)"))]
    pub fn add_text_container(&self, container: &NsTextContainer) {
        let _ = container;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.insertTextContainer(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertTextContainer(_:at:)"))]
    pub fn insert_text_container(&self, container: &NsTextContainer, index: isize) {
        let _ = (container, index);
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.removeTextContainer(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTextContainer(at:)"))]
    pub fn remove_text_container(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.textContainerChangedGeometry(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textContainerChangedGeometry(_:)")
    )]
    pub fn text_container_changed_geometry(&self, container: &NsTextContainer) {
        let _ = container;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.showsInvisibleCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsInvisibleCharacters"))]
    pub fn shows_invisible_characters(&self) -> bool {
        match self.absent {}
    }
}

impl NsLayoutManager {
    /// Sets `UIKit.NSLayoutManager.showsInvisibleCharacters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsInvisibleCharacters", set)
    )]
    pub fn set_shows_invisible_characters(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.showsControlCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsControlCharacters"))]
    pub fn shows_control_characters(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.showsControlCharacters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsControlCharacters", set)
    )]
    pub fn set_shows_control_characters(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading"))]
    pub fn uses_font_leading(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading", set))]
    pub fn set_uses_font_leading(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.allowsNonContiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsNonContiguousLayout"))]
    pub fn allows_non_contiguous_layout(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.allowsNonContiguousLayout`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsNonContiguousLayout", set)
    )]
    pub fn set_allows_non_contiguous_layout(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.hasNonContiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasNonContiguousLayout"))]
    pub fn has_non_contiguous_layout(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.limitsLayoutForSuspiciousContents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "limitsLayoutForSuspiciousContents")
    )]
    pub fn limits_layout_for_suspicious_contents(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.limitsLayoutForSuspiciousContents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "limitsLayoutForSuspiciousContents", set)
    )]
    pub fn set_limits_layout_for_suspicious_contents(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
