// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextLayoutManager {
    /// `AppKit.NSTextLayoutManager.ensureLayout(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ensureLayout(for:)"))]
    pub fn ensure_layout_for_ns_text_range(&self, range: &NsTextRange) {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.ensureLayout(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ensureLayout(for:)"))]
    pub fn ensure_layout_for_cg_rect(&self, bounds: CgRect) {
        let _ = bounds;
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.invalidateLayout(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateLayout(for:)"))]
    pub fn invalidate_layout(&self, range: &NsTextRange) {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.textLayoutFragment(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textLayoutFragment(for:)"))]
    pub fn text_layout_fragment_for_cg_point(
        &self,
        position: CgPoint,
    ) -> Option<NsTextLayoutFragment> {
        let _ = position;
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.textLayoutFragment(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textLayoutFragment(for:)"))]
    pub fn text_layout_fragment_for_any_ns_text_location(
        &self,
        location: &AnyNsTextLocation,
    ) -> Option<NsTextLayoutFragment> {
        let _ = location;
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.enumerateTextLayoutFragments(from:options:using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "enumerateTextLayoutFragments(from:options:using:)",
            callback = "during"
        )
    )]
    pub fn enumerate_text_layout_fragments(
        &self,
        location: Option<&AnyNsTextLocation>,
        options: NsTextLayoutFragmentEnumerationOptions,
        block: Box<dyn FnMut(NsTextLayoutFragment) -> bool>,
    ) -> Option<AnyNsTextLocation> {
        let _ = (location, options, block);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.textSelections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textSelections"))]
    pub fn text_selections(&self) -> Vec<NsTextSelection> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextLayoutManager.textSelections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textSelections", set))]
    pub fn set_text_selections(&self, value: &[&NsTextSelection]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.textSelectionNavigation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textSelectionNavigation"))]
    pub fn text_selection_navigation(&self) -> NsTextSelectionNavigation {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextLayoutManager.textSelectionNavigation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textSelectionNavigation", set)
    )]
    pub fn set_text_selection_navigation(&self, value: &NsTextSelectionNavigation) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTextLayoutManager {
    /// `AppKit.NSTextLayoutManager.addRenderingAttribute(_:value:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addRenderingAttribute(_:value:for:)")
    )]
    pub fn add_rendering_attribute(
        &self,
        rendering_attribute: &NsAttributedStringKey,
        value: Option<&NsObject>,
        text_range: &NsTextRange,
    ) {
        let _ = (rendering_attribute, value, text_range);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.removeRenderingAttribute(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeRenderingAttribute(_:for:)")
    )]
    pub fn remove_rendering_attribute(
        &self,
        rendering_attribute: &NsAttributedStringKey,
        text_range: &NsTextRange,
    ) {
        let _ = (rendering_attribute, text_range);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.invalidateRenderingAttributes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateRenderingAttributes(for:)")
    )]
    pub fn invalidate_rendering_attributes(&self, text_range: &NsTextRange) {
        let _ = text_range;
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.replaceContents(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceContents(in:with:)"))]
    pub fn replace_contents_in_with_ns_text_element(
        &self,
        range: &NsTextRange,
        text_elements: &[&NsTextElement],
    ) {
        let _ = (range, text_elements);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.replaceContents(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceContents(in:with:)"))]
    pub fn replace_contents_in_with_ns_attributed_string(
        &self,
        range: &NsTextRange,
        attributed_string: &NsAttributedString,
    ) {
        let _ = (range, attributed_string);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.documentRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentRange"))]
    pub fn document_range(&self) -> NsTextRange {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.textRange(for:enclosing:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textRange(for:enclosing:)"))]
    pub fn text_range(
        &self,
        selection_granularity: NsTextSelectionGranularity,
        location: &AnyNsTextLocation,
    ) -> Option<NsTextRange> {
        let _ = (selection_granularity, location);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.location(_:offsetBy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(_:offsetBy:)"))]
    pub fn location(
        &self,
        location: &AnyNsTextLocation,
        offset: isize,
    ) -> Option<AnyNsTextLocation> {
        let _ = (location, offset);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.offset(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "offset(from:to:)"))]
    pub fn offset(&self, from: &AnyNsTextLocation, to: &AnyNsTextLocation) -> isize {
        let _ = (from, to);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.baseWritingDirection(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "baseWritingDirection(at:)"))]
    pub fn base_writing_direction(
        &self,
        location: &AnyNsTextLocation,
    ) -> NsTextSelectionNavigationWritingDirection {
        let _ = location;
        match self.absent {}
    }
}

impl NsTextLayoutManager {
    /// `AppKit.NSTextLayoutManager.lineFragmentRange(for:inContainerAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "lineFragmentRange(for:inContainerAt:)")
    )]
    pub fn line_fragment_range(
        &self,
        point: CgPoint,
        location: &AnyNsTextLocation,
    ) -> Option<NsTextRange> {
        let _ = (point, location);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.textLayoutOrientation(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textLayoutOrientation(at:)"))]
    pub fn text_layout_orientation(
        &self,
        location: &AnyNsTextLocation,
    ) -> NsTextSelectionNavigationLayoutOrientation {
        let _ = location;
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutManager.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
