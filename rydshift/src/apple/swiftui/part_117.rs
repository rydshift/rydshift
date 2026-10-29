// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ViewAlignedScrollTargetBehaviorLimitBehavior {
    /// `SwiftUI.ViewAlignedScrollTargetBehavior.LimitBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ViewAlignedScrollTargetBehaviorLimitBehavior {
        platform.never()
    }

    /// `SwiftUI.ViewAlignedScrollTargetBehavior.LimitBehavior.always`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "always"))]
    pub fn always(platform: Platform) -> ViewAlignedScrollTargetBehaviorLimitBehavior {
        platform.never()
    }

    /// `SwiftUI.ViewAlignedScrollTargetBehavior.LimitBehavior.alwaysByFew`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alwaysByFew"))]
    pub fn always_by_few(platform: Platform) -> ViewAlignedScrollTargetBehaviorLimitBehavior {
        platform.never()
    }

    /// `SwiftUI.ViewAlignedScrollTargetBehavior.LimitBehavior.alwaysByOne`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alwaysByOne"))]
    pub fn always_by_one(platform: Platform) -> ViewAlignedScrollTargetBehaviorLimitBehavior {
        platform.never()
    }

    /// `SwiftUI.ViewAlignedScrollTargetBehavior.LimitBehavior.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> ViewAlignedScrollTargetBehaviorLimitBehavior {
        platform.never()
    }
}

/// `SwiftUICore.ViewBuilder`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.ViewBuilder"))]
pub struct ViewBuilder {
    pub(crate) absent: Absent,
}

impl Clone for ViewBuilder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ViewBuilder {
    /// `SwiftUICore.ViewBuilder.buildBlock()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "buildBlock()"))]
    pub fn build_block(platform: Platform) -> EmptyView {
        platform.never()
    }
}

/// `SwiftUICore.ViewDimensions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ViewDimensions")
)]
pub struct ViewDimensions {
    pub(crate) absent: Absent,
}

impl Clone for ViewDimensions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ViewDimensions {
    /// `SwiftUICore.ViewDimensions.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.ViewDimensions.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "height"))]
    pub fn height(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.ViewDimensions.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get_horizontal_alignment(&self, guide: &HorizontalAlignment) -> f64 {
        let _ = guide;
        match self.absent {}
    }

    /// `SwiftUICore.ViewDimensions.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get_vertical_alignment(&self, guide: &VerticalAlignment) -> f64 {
        let _ = guide;
        match self.absent {}
    }
}

/// `SwiftUICore.ViewSpacing`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.ViewSpacing"))]
pub struct ViewSpacing {
    pub(crate) absent: Absent,
}

impl Clone for ViewSpacing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ViewSpacing {
    /// `SwiftUICore.ViewSpacing.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> ViewSpacing {
        platform.never()
    }

    /// `SwiftUICore.ViewSpacing.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ViewSpacing {
        platform.never()
    }

    /// `SwiftUICore.ViewSpacing.formUnion(_:edges:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formUnion(_:edges:)"))]
    pub fn form_union(&mut self, other: &ViewSpacing, edges: &EdgeSet) {
        let _ = (other, edges);
        match self.absent {}
    }

    /// `SwiftUICore.ViewSpacing.union(_:edges:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:edges:)"))]
    pub fn union_(&self, other: &ViewSpacing, edges: &EdgeSet) -> ViewSpacing {
        let _ = (other, edges);
        match self.absent {}
    }

    /// `SwiftUICore.ViewSpacing.distance(to:along:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "distance(to:along:)"))]
    pub fn distance(&self, next: &ViewSpacing, axis: Axis) -> f64 {
        let _ = (next, axis);
        match self.absent {}
    }
}

/// `SwiftUICore.Visibility`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.Visibility"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Visibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "visible"))]
    Visible,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hidden"))]
    Hidden,
}

/// `SwiftUI.WheelDatePickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.WheelDatePickerStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct WheelDatePickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for WheelDatePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WheelDatePickerStyle {
    /// `SwiftUI.WheelDatePickerStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init()",
            main_actor,
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn new(main: MainThread) -> WheelDatePickerStyle {
        main.never()
    }
}

/// `SwiftUI.WheelPickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.WheelPickerStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct WheelPickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for WheelPickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
