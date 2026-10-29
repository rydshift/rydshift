// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiLayoutGuide {
    /// `UIKit.UILayoutGuide.constraintsAffectingLayout(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraintsAffectingLayout(for:)")
    )]
    pub fn constraints_affecting_layout(
        &self,
        axis: NsLayoutConstraintAxis,
    ) -> Vec<NsLayoutConstraint> {
        let _ = axis;
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.hasAmbiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasAmbiguousLayout"))]
    pub fn has_ambiguous_layout(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.layoutFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutFrame"))]
    pub fn layout_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.owningView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "owningView"))]
    pub fn owning_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UILayoutGuide.owningView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "owningView", set))]
    pub fn set_owning_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UILayoutGuide.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.leadingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingAnchor"))]
    pub fn leading_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.trailingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingAnchor"))]
    pub fn trailing_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.leftAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftAnchor"))]
    pub fn left_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }
}

impl UiLayoutGuide {
    /// `UIKit.UILayoutGuide.rightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightAnchor"))]
    pub fn right_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.topAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topAnchor"))]
    pub fn top_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.bottomAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomAnchor"))]
    pub fn bottom_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.widthAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthAnchor"))]
    pub fn width_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.heightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightAnchor"))]
    pub fn height_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.centerXAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerXAnchor"))]
    pub fn center_x_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.centerYAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerYAnchor"))]
    pub fn center_y_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiLayoutGuide> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UILayoutGuide.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLayoutGuide {
        main.never()
    }

    /// `UIKit.UILayoutGuide.frame(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(in:)"))]
    pub fn frame(&self, reference_view: &UiView) -> Option<CgRect> {
        let _ = reference_view;
        match self.absent {}
    }
}

impl UiLayoutGuide {
    /// `UIKit.UILayoutGuide.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `any UIKit.UILayoutGuideAspectFitting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UILayoutGuideAspectFitting")
)]
pub struct AnyUiLayoutGuideAspectFitting {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiLayoutGuideAspectFitting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiLayoutGuideAspectFitting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiLayoutGuideAspectFitting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UILayoutPriority`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UILayoutPriority"))]
pub struct UiLayoutPriority {
    pub(crate) absent: Absent,
}

impl Clone for UiLayoutPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
