// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AccessibilityTraits {
    /// `SwiftUI.AccessibilityTraits.intersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:)"))]
    pub fn intersection(&self, other: &AccessibilityTraits) -> AccessibilityTraits {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTraits.formIntersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formIntersection(_:)"))]
    pub fn form_intersection(&mut self, other: &AccessibilityTraits) {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTraits.symmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symmetricDifference(_:)"))]
    pub fn symmetric_difference(&self, other: &AccessibilityTraits) -> AccessibilityTraits {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTraits.formSymmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formSymmetricDifference(_:)"))]
    pub fn form_symmetric_difference(&mut self, other: &AccessibilityTraits) {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTraits.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, member: &AccessibilityTraits) -> bool {
        let _ = member;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTraits.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&mut self, member: &AccessibilityTraits) -> Option<AccessibilityTraits> {
        let _ = member;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTraits.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update(&mut self, new_member: &AccessibilityTraits) -> Option<AccessibilityTraits> {
        let _ = new_member;
        match self.absent {}
    }
}

/// `SwiftUI.AccessibilityZoomGestureAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityZoomGestureAction")
)]
pub struct AccessibilityZoomGestureAction {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityZoomGestureAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessibilityZoomGestureAction {
    /// `SwiftUI.AccessibilityZoomGestureAction.direction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "direction"))]
    pub fn direction(&self) -> AccessibilityZoomGestureActionDirection {
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityZoomGestureAction.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> UnitPoint {
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityZoomGestureAction.point`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "point"))]
    pub fn point(&self) -> CgPoint {
        match self.absent {}
    }
}

/// `SwiftUI.AccessibilityZoomGestureAction.Direction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUI.AccessibilityZoomGestureAction.Direction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AccessibilityZoomGestureActionDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "zoomIn"))]
    ZoomIn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "zoomOut"))]
    ZoomOut,
}

/// `SwiftUI.AccessoryBarActionButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.AccessoryBarActionButtonStyle",
        available = "macOS 15.0"
    )
)]
pub struct AccessoryBarActionButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryBarActionButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryBarActionButtonStyle {
    /// `SwiftUI.AccessoryBarActionButtonStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> AccessoryBarActionButtonStyle {
        platform.never()
    }

    /// `SwiftUI.AccessoryBarActionButtonStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "makeBody(configuration:)",
            main_actor,
            available = "macOS 15.0"
        )
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &PrimitiveButtonStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.AccessoryBarButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.AccessoryBarButtonStyle",
        available = "macOS 15.0"
    )
)]
pub struct AccessoryBarButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryBarButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryBarButtonStyle {
    /// `SwiftUI.AccessoryBarButtonStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> AccessoryBarButtonStyle {
        platform.never()
    }

    /// `SwiftUI.AccessoryBarButtonStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "makeBody(configuration:)",
            main_actor,
            available = "macOS 15.0"
        )
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &PrimitiveButtonStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.AccessoryCircularCapacityGaugeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessoryCircularCapacityGaugeStyle")
)]
pub struct AccessoryCircularCapacityGaugeStyle {
    pub(crate) absent: Absent,
}

impl Clone for AccessoryCircularCapacityGaugeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessoryCircularCapacityGaugeStyle {
    /// `SwiftUI.AccessoryCircularCapacityGaugeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AccessoryCircularCapacityGaugeStyle {
        main.never()
    }

    /// `SwiftUI.AccessoryCircularCapacityGaugeStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &GaugeStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}
