// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextLayoutFragment {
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

    /// `UIKit.NSTextLayoutFragment.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsTextLayoutFragment {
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
    rydshift_tool::apple(structure = "UIKit.NSTextLayoutFragment.EnumerationOptions")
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
    /// `UIKit.NSTextLayoutFragment.EnumerationOptions.reverse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "reverse"))]
    pub fn reverse(platform: Platform) -> NsTextLayoutFragmentEnumerationOptions {
        platform.never()
    }

    /// `UIKit.NSTextLayoutFragment.EnumerationOptions.estimatesSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "estimatesSize"))]
    pub fn estimates_size(platform: Platform) -> NsTextLayoutFragmentEnumerationOptions {
        platform.never()
    }

    /// `UIKit.NSTextLayoutFragment.EnumerationOptions.ensuresLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ensuresLayout"))]
    pub fn ensures_layout(platform: Platform) -> NsTextLayoutFragmentEnumerationOptions {
        platform.never()
    }

    /// `UIKit.NSTextLayoutFragment.EnumerationOptions.ensuresExtraLineFragment`.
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

/// `UIKit.NSTextLayoutFragment.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.NSTextLayoutFragment.State")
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

/// `UIKit.NSTextLayoutManager`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextLayoutManager"))]
pub struct NsTextLayoutManager {
    pub(crate) absent: Absent,
}

impl Clone for NsTextLayoutManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextLayoutManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextLayoutManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextLayoutManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}
