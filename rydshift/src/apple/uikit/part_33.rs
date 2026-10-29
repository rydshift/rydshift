// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextLayoutFragment {
    /// `UIKit.NSTextLayoutFragment.init(textElement:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textElement:range:)"))]
    pub fn with_text_element_range(
        platform: Platform,
        text_element: &NsTextElement,
        range_in_element: Option<&NsTextRange>,
    ) -> NsTextLayoutFragment {
        let _ = (text_element, range_in_element);
        platform.never()
    }

    /// `UIKit.NSTextLayoutFragment.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextLayoutFragment> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextLayoutFragment.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.textElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textElement"))]
    pub fn text_element(&self) -> Option<NsTextElement> {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.rangeInElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeInElement"))]
    pub fn range_in_element(&self) -> NsTextRange {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.textLineFragments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLineFragments"))]
    pub fn text_line_fragments(&self) -> Vec<NsTextLineFragment> {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.textLineFragment(forVerticalOffset:requiresExactMatch:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textLineFragment(forVerticalOffset:requiresExactMatch:)")
    )]
    pub fn text_line_fragment_for_vertical_offset_requires_exact_match(
        &self,
        vertical_offset: f64,
        requires_exact_match: bool,
    ) -> Option<NsTextLineFragment> {
        let _ = (vertical_offset, requires_exact_match);
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.textLineFragment(for:isUpstreamAffinity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textLineFragment(for:isUpstreamAffinity:)")
    )]
    pub fn text_line_fragment_for_is_upstream_affinity(
        &self,
        text_location: &AnyNsTextLocation,
        is_upstream_affinity: bool,
    ) -> Option<NsTextLineFragment> {
        let _ = (text_location, is_upstream_affinity);
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.layoutQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutQueue"))]
    pub fn layout_queue(&self) -> Option<OperationQueue> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutFragment.layoutQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutQueue", set))]
    pub fn set_layout_queue(&self, value: Option<&OperationQueue>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTextLayoutFragment {
    /// `UIKit.NSTextLayoutFragment.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsTextLayoutFragmentState {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.invalidateLayout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateLayout()"))]
    pub fn invalidate_layout(&self) {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.layoutFragmentFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutFragmentFrame"))]
    pub fn layout_fragment_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.renderingSurfaceBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "renderingSurfaceBounds"))]
    pub fn rendering_surface_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.leadingPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingPadding"))]
    pub fn leading_padding(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.trailingPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingPadding"))]
    pub fn trailing_padding(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.topMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topMargin"))]
    pub fn top_margin(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.bottomMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomMargin"))]
    pub fn bottom_margin(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.draw(at:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(at:in:)"))]
    pub fn draw(&self, point: CgPoint, context: &CgContext) {
        let _ = (point, context);
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.textAttachmentViewProviders`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textAttachmentViewProviders")
    )]
    pub fn text_attachment_view_providers(&self) -> Vec<NsTextAttachmentViewProvider> {
        match self.absent {}
    }
}

impl NsTextLayoutFragment {
    /// `UIKit.NSTextLayoutFragment.frameForTextAttachment(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frameForTextAttachment(at:)"))]
    pub fn frame_for_text_attachment(&self, location: &AnyNsTextLocation) -> CgRect {
        let _ = location;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextLayoutFragment {
        platform.never()
    }

    /// `UIKit.NSTextLayoutFragment.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutFragment.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSTextLayoutFragment.EnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextLayoutFragment.EnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextLayoutFragmentEnumerationOptions(pub usize);

impl std::ops::BitOr for NsTextLayoutFragmentEnumerationOptions {
    type Output = NsTextLayoutFragmentEnumerationOptions;

    fn bitor(
        self,
        other: NsTextLayoutFragmentEnumerationOptions,
    ) -> NsTextLayoutFragmentEnumerationOptions {
        NsTextLayoutFragmentEnumerationOptions(self.0 | other.0)
    }
}

impl NsTextLayoutFragmentEnumerationOptions {
    /// `UIKit.NSTextLayoutFragment.EnumerationOptions.reverse`.
    pub const REVERSE: NsTextLayoutFragmentEnumerationOptions =
        NsTextLayoutFragmentEnumerationOptions(1);

    /// `UIKit.NSTextLayoutFragment.EnumerationOptions.estimatesSize`.
    pub const ESTIMATES_SIZE: NsTextLayoutFragmentEnumerationOptions =
        NsTextLayoutFragmentEnumerationOptions(2);

    /// `UIKit.NSTextLayoutFragment.EnumerationOptions.ensuresLayout`.
    pub const ENSURES_LAYOUT: NsTextLayoutFragmentEnumerationOptions =
        NsTextLayoutFragmentEnumerationOptions(4);

    /// `UIKit.NSTextLayoutFragment.EnumerationOptions.ensuresExtraLineFragment`.
    pub const ENSURES_EXTRA_LINE_FRAGMENT: NsTextLayoutFragmentEnumerationOptions =
        NsTextLayoutFragmentEnumerationOptions(8);
}

/// `UIKit.NSTextLayoutFragment.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextLayoutFragment.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextLayoutFragmentState(pub usize);
