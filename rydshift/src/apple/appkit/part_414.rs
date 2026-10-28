// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextLayoutFragment {
    /// `AppKit.NSTextLayoutFragment.init(textElement:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textElement:range:)"))]
    pub fn with_text_element_range(
        platform: Platform,
        text_element: &NsTextElement,
        range_in_element: Option<&NsTextRange>,
    ) -> NsTextLayoutFragment {
        let _ = (text_element, range_in_element);
        platform.never()
    }

    /// `AppKit.NSTextLayoutFragment.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextLayoutFragment> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTextLayoutFragment.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.textElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textElement"))]
    pub fn text_element(&self) -> Option<NsTextElement> {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.rangeInElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeInElement"))]
    pub fn range_in_element(&self) -> NsTextRange {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.textLineFragments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLineFragments"))]
    pub fn text_line_fragments(&self) -> Vec<NsTextLineFragment> {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.textLineFragment(forVerticalOffset:requiresExactMatch:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textLineFragment(forVerticalOffset:requiresExactMatch:)")
    )]
    pub fn text_line_fragment(
        &self,
        vertical_offset: f64,
        requires_exact_match: bool,
    ) -> Option<NsTextLineFragment> {
        let _ = (vertical_offset, requires_exact_match);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.layoutQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutQueue"))]
    pub fn layout_queue(&self) -> Option<OperationQueue> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextLayoutFragment.layoutQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutQueue", set))]
    pub fn set_layout_queue(&self, value: Option<&OperationQueue>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsTextLayoutFragmentState {
        match self.absent {}
    }
}

impl NsTextLayoutFragment {
    /// `AppKit.NSTextLayoutFragment.invalidateLayout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateLayout()"))]
    pub fn invalidate_layout(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.layoutFragmentFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutFragmentFrame"))]
    pub fn layout_fragment_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.renderingSurfaceBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "renderingSurfaceBounds"))]
    pub fn rendering_surface_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.leadingPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingPadding"))]
    pub fn leading_padding(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.trailingPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingPadding"))]
    pub fn trailing_padding(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.topMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topMargin"))]
    pub fn top_margin(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.bottomMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomMargin"))]
    pub fn bottom_margin(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.draw(at:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(at:in:)"))]
    pub fn draw(&self, point: CgPoint, context: &CgContext) {
        let _ = (point, context);
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.textAttachmentViewProviders`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textAttachmentViewProviders")
    )]
    pub fn text_attachment_view_providers(&self) -> Vec<NsTextAttachmentViewProvider> {
        match self.absent {}
    }

    /// `AppKit.NSTextLayoutFragment.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsTextLayoutFragment {
    /// `AppKit.NSTextLayoutFragment.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSTextLayoutFragment.EnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTextLayoutFragment.EnumerationOptions")
)]
pub struct NsTextLayoutFragmentEnumerationOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsTextLayoutFragmentEnumerationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextLayoutFragmentEnumerationOptions {
    /// `AppKit.NSTextLayoutFragment.EnumerationOptions.reverse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "reverse"))]
    pub fn reverse(platform: Platform) -> NsTextLayoutFragmentEnumerationOptions {
        platform.never()
    }

    /// `AppKit.NSTextLayoutFragment.EnumerationOptions.estimatesSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "estimatesSize"))]
    pub fn estimates_size(platform: Platform) -> NsTextLayoutFragmentEnumerationOptions {
        platform.never()
    }

    /// `AppKit.NSTextLayoutFragment.EnumerationOptions.ensuresLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ensuresLayout"))]
    pub fn ensures_layout(platform: Platform) -> NsTextLayoutFragmentEnumerationOptions {
        platform.never()
    }

    /// `AppKit.NSTextLayoutFragment.EnumerationOptions.ensuresExtraLineFragment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ensuresExtraLineFragment")
    )]
    pub fn ensures_extra_line_fragment(
        platform: Platform,
    ) -> NsTextLayoutFragmentEnumerationOptions {
        platform.never()
    }
}

/// `AppKit.NSTextLayoutFragment.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTextLayoutFragment.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextLayoutFragmentState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "estimatedUsageBounds"))]
    EstimatedUsageBounds,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "calculatedUsageBounds"))]
    CalculatedUsageBounds,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "layoutAvailable"))]
    LayoutAvailable,
}
