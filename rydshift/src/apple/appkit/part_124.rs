// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionViewFlowLayout {
    /// `AppKit.NSCollectionViewFlowLayout.minimumLineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineSpacing"))]
    pub fn minimum_line_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.minimumLineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineSpacing", set))]
    pub fn set_minimum_line_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.minimumInteritemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumInteritemSpacing"))]
    pub fn minimum_interitem_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.minimumInteritemSpacing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumInteritemSpacing", set)
    )]
    pub fn set_minimum_interitem_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.itemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSize"))]
    pub fn item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.itemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSize", set))]
    pub fn set_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.estimatedItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedItemSize"))]
    pub fn estimated_item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.estimatedItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedItemSize", set))]
    pub fn set_estimated_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection"))]
    pub fn scroll_direction(&self) -> NsCollectionViewScrollDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection", set))]
    pub fn set_scroll_direction(&self, value: NsCollectionViewScrollDirection) {
        let _ = value;
        match self.absent {}
    }
}

impl NsCollectionViewFlowLayout {
    /// `AppKit.NSCollectionViewFlowLayout.headerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerReferenceSize"))]
    pub fn header_reference_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.headerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerReferenceSize", set))]
    pub fn set_header_reference_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.footerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerReferenceSize"))]
    pub fn footer_reference_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.footerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerReferenceSize", set))]
    pub fn set_footer_reference_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.sectionInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionInset"))]
    pub fn section_inset(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.sectionInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionInset", set))]
    pub fn set_section_inset(&self, value: NsEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.sectionHeadersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionHeadersPinToVisibleBounds")
    )]
    pub fn section_headers_pin_to_visible_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.sectionHeadersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionHeadersPinToVisibleBounds", set)
    )]
    pub fn set_section_headers_pin_to_visible_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.sectionFootersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionFootersPinToVisibleBounds")
    )]
    pub fn section_footers_pin_to_visible_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.sectionFootersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionFootersPinToVisibleBounds", set)
    )]
    pub fn set_section_footers_pin_to_visible_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsCollectionViewFlowLayout {
    /// `AppKit.NSCollectionViewFlowLayout.section(atIndexIsCollapsed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "section(atIndexIsCollapsed:)")
    )]
    pub fn section(&self, section_index: isize) -> bool {
        let _ = section_index;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.collapseSection(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "collapseSection(at:)"))]
    pub fn collapse_section(&self, section_index: isize) {
        let _ = section_index;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.expandSection(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "expandSection(at:)"))]
    pub fn expand_section(&self, section_index: isize) {
        let _ = section_index;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsCollectionViewFlowLayout> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSCollectionViewFlowLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewFlowLayout {
        main.never()
    }
}
