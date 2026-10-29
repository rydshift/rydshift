// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.ViewAlignedScrollTargetBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ViewAlignedScrollTargetBehavior")
)]
pub struct ViewAlignedScrollTargetBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ViewAlignedScrollTargetBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ViewAlignedScrollTargetBehavior {
    /// `SwiftUI.ViewAlignedScrollTargetBehavior.init(limitBehavior:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(limitBehavior:)"))]
    pub fn with_limit_behavior(
        platform: Platform,
        limit_behavior: &ViewAlignedScrollTargetBehaviorLimitBehavior,
    ) -> ViewAlignedScrollTargetBehavior {
        let _ = limit_behavior;
        platform.never()
    }

    /// `SwiftUI.ViewAlignedScrollTargetBehavior.init(limitBehavior:anchor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(limitBehavior:anchor:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn with_limit_behavior_anchor(
        platform: Platform,
        since: Since26_0,
        limit_behavior: &ViewAlignedScrollTargetBehaviorLimitBehavior,
        anchor: Option<&UnitPoint>,
    ) -> ViewAlignedScrollTargetBehavior {
        let _ = (since, limit_behavior, anchor);
        platform.never()
    }

    /// `SwiftUI.ViewAlignedScrollTargetBehavior.init(anchor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(anchor:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn with_anchor(
        platform: Platform,
        since: Since26_0,
        anchor: Option<&UnitPoint>,
    ) -> ViewAlignedScrollTargetBehavior {
        let _ = (since, anchor);
        platform.never()
    }
}

/// `SwiftUI.ViewAlignedScrollTargetBehavior.LimitBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ViewAlignedScrollTargetBehavior.LimitBehavior")
)]
pub struct ViewAlignedScrollTargetBehaviorLimitBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ViewAlignedScrollTargetBehaviorLimitBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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

/// `SwiftUI.ViewBuilder`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ViewBuilder"))]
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
    /// `SwiftUI.ViewBuilder.buildBlock()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "buildBlock()"))]
    pub fn build_block(platform: Platform) -> EmptyView {
        platform.never()
    }
}

/// `SwiftUI.ViewDimensions`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ViewDimensions"))]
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
    /// `SwiftUI.ViewDimensions.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUI.ViewDimensions.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "height"))]
    pub fn height(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUI.ViewDimensions.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get_horizontal_alignment(&self, guide: &HorizontalAlignment) -> f64 {
        let _ = guide;
        match self.absent {}
    }

    /// `SwiftUI.ViewDimensions.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get_vertical_alignment(&self, guide: &VerticalAlignment) -> f64 {
        let _ = guide;
        match self.absent {}
    }
}

/// `SwiftUI.ViewSpacing`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ViewSpacing"))]
pub struct ViewSpacing {
    pub(crate) absent: Absent,
}

impl Clone for ViewSpacing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
