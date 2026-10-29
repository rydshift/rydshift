// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiShape {
    /// `UIKit.UIShape.rect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rect"))]
    pub fn rect(platform: Platform) -> UiShape {
        platform.never()
    }

    /// `UIKit.UIShape.capsule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "capsule"))]
    pub fn capsule(platform: Platform) -> UiShape {
        platform.never()
    }

    /// `UIKit.UIShape.circle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "circle"))]
    pub fn circle(platform: Platform) -> UiShape {
        platform.never()
    }

    /// `UIKit.UIShape.rect(cornerRadius:cornerCurve:maskedCorners:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "rect(cornerRadius:cornerCurve:maskedCorners:)")
    )]
    pub fn rect_corner_radius_corner_curve_masked_corners(
        platform: Platform,
        corner_radius: f64,
        corner_curve: UiCornerCurve,
        masked_corners: UiRectCorner,
    ) -> UiShape {
        let _ = (corner_radius, corner_curve, masked_corners);
        platform.never()
    }

    /// `UIKit.UIShape.fixedRect(_:cornerRadius:cornerCurve:maskedCorners:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "fixedRect(_:cornerRadius:cornerCurve:maskedCorners:)"
        )
    )]
    pub fn fixed_rect(
        platform: Platform,
        rect: CgRect,
        corner_radius: f64,
        corner_curve: UiCornerCurve,
        masked_corners: UiRectCorner,
    ) -> UiShape {
        let _ = (rect, corner_radius, corner_curve, masked_corners);
        platform.never()
    }

    /// `UIKit.UIShape.path(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "path(_:)"))]
    pub fn path(platform: Platform, path: &UiBezierPath) -> UiShape {
        let _ = path;
        platform.never()
    }

    /// `UIKit.UIShape.inset(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inset(by:)"))]
    pub fn inset_by_ui_edge_insets(&self, insets: UiEdgeInsets) -> UiShape {
        let _ = insets;
        match self.absent {}
    }

    /// `UIKit.UIShape.inset(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inset(by:)"))]
    pub fn inset_by_f64(&self, amount: f64) -> UiShape {
        let _ = amount;
        match self.absent {}
    }

    /// `UIKit.UIShape.resolve(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolve(in:)"))]
    pub fn resolve(&self, context: &UiShapeResolutionContext) -> UiShapeResolved {
        let _ = context;
        match self.absent {}
    }

    /// `UIKit.UIShape.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

impl UiShape {
    /// `UIKit.UIShape.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `any UIKit.UIShapeProvider`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "UIKit.UIShapeProvider"))]
pub struct AnyUiShapeProvider {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiShapeProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiShapeProvider {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiShapeProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIShape.ResolutionContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIShape.ResolutionContext")
)]
pub struct UiShapeResolutionContext {
    pub(crate) absent: Absent,
}

impl Clone for UiShapeResolutionContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiShapeResolutionContext {
    /// `UIKit.UIShape.ResolutionContext.contentShape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentShape"))]
    pub fn content_shape(&self) -> UiShapeResolved {
        match self.absent {}
    }

    /// Sets `UIKit.UIShape.ResolutionContext.contentShape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentShape", set))]
    pub fn set_content_shape(&mut self, value: &UiShapeResolved) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIShape.Resolved`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIShape.Resolved"))]
pub struct UiShapeResolved {
    pub(crate) absent: Absent,
}

impl Clone for UiShapeResolved {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiShapeResolved {
    /// `UIKit.UIShape.Resolved.shape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shape"))]
    pub fn shape(&self) -> UiShape {
        match self.absent {}
    }

    /// `UIKit.UIShape.Resolved.boundingRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundingRect"))]
    pub fn bounding_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIShape.Resolved.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path"))]
    pub fn path(&self) -> UiBezierPath {
        match self.absent {}
    }

    /// `UIKit.UIShape.Resolved.inset(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inset(by:)"))]
    pub fn inset_by_ui_edge_insets(&self, insets: UiEdgeInsets) -> UiShapeResolved {
        let _ = insets;
        match self.absent {}
    }

    /// `UIKit.UIShape.Resolved.inset(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inset(by:)"))]
    pub fn inset_by_f64(&self, amount: f64) -> UiShapeResolved {
        let _ = amount;
        match self.absent {}
    }

    /// `UIKit.UIShape.Resolved.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIShape.Resolved.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
