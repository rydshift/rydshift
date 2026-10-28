// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextLayoutManager {
    /// `UIKit.NSTextLayoutManager.invalidateLayout(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateLayout(for:)"))]
    pub fn invalidate_layout(&self, range: &NsTextRange) {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.textLayoutFragment(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textLayoutFragment(for:)"))]
    pub fn text_layout_fragment(&self, position: CgPoint) -> Option<NsTextLayoutFragment> {
        let _ = position;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.textSelections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textSelections"))]
    pub fn text_selections(&self) -> Vec<NsTextSelection> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutManager.textSelections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textSelections", set))]
    pub fn set_text_selections(&self, value: &[&NsTextSelection]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.textSelectionNavigation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textSelectionNavigation"))]
    pub fn text_selection_navigation(&self) -> NsTextSelectionNavigation {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextLayoutManager.textSelectionNavigation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textSelectionNavigation", set)
    )]
    pub fn set_text_selection_navigation(&self, value: &NsTextSelectionNavigation) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.addRenderingAttribute(_:value:for:)`.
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

    /// `UIKit.NSTextLayoutManager.removeRenderingAttribute(_:for:)`.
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

    /// `UIKit.NSTextLayoutManager.invalidateRenderingAttributes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateRenderingAttributes(for:)")
    )]
    pub fn invalidate_rendering_attributes(&self, text_range: &NsTextRange) {
        let _ = text_range;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.replaceContents(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceContents(in:with:)"))]
    pub fn replace_contents_in_with_ns_text_element(
        &self,
        range: &NsTextRange,
        text_elements: &[&NsTextElement],
    ) {
        let _ = (range, text_elements);
        match self.absent {}
    }
}

impl NsTextLayoutManager {
    /// `UIKit.NSTextLayoutManager.replaceContents(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceContents(in:with:)"))]
    pub fn replace_contents_in_with_ns_attributed_string(
        &self,
        range: &NsTextRange,
        attributed_string: &NsAttributedString,
    ) {
        let _ = (range, attributed_string);
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.documentRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentRange"))]
    pub fn document_range(&self) -> NsTextRange {
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSTextLayoutManager.SegmentOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.NSTextLayoutManager.SegmentOptions")
)]
pub struct NsTextLayoutManagerSegmentOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsTextLayoutManagerSegmentOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextLayoutManagerSegmentOptions {
    /// `UIKit.NSTextLayoutManager.SegmentOptions.rangeNotRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rangeNotRequired"))]
    pub fn range_not_required(platform: Platform) -> NsTextLayoutManagerSegmentOptions {
        platform.never()
    }

    /// `UIKit.NSTextLayoutManager.SegmentOptions.middleFragmentsExcluded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "middleFragmentsExcluded")
    )]
    pub fn middle_fragments_excluded(platform: Platform) -> NsTextLayoutManagerSegmentOptions {
        platform.never()
    }

    /// `UIKit.NSTextLayoutManager.SegmentOptions.headSegmentExtended`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "headSegmentExtended")
    )]
    pub fn head_segment_extended(platform: Platform) -> NsTextLayoutManagerSegmentOptions {
        platform.never()
    }

    /// `UIKit.NSTextLayoutManager.SegmentOptions.tailSegmentExtended`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "tailSegmentExtended")
    )]
    pub fn tail_segment_extended(platform: Platform) -> NsTextLayoutManagerSegmentOptions {
        platform.never()
    }

    /// `UIKit.NSTextLayoutManager.SegmentOptions.upstreamAffinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "upstreamAffinity"))]
    pub fn upstream_affinity(platform: Platform) -> NsTextLayoutManagerSegmentOptions {
        platform.never()
    }
}

/// `UIKit.NSTextLayoutManager.SegmentType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.NSTextLayoutManager.SegmentType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextLayoutManagerSegmentType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selection"))]
    Selection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "highlight"))]
    Highlight,
}

/// `UIKit.NSTextLineFragment`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextLineFragment"))]
pub struct NsTextLineFragment {
    pub(crate) absent: Absent,
}

impl Clone for NsTextLineFragment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextLineFragment {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextLineFragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextLineFragment> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextLineFragment) -> bool {
        let _ = other;
        match self.absent {}
    }
}
