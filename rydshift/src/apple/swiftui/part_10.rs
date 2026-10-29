// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyTransition {
    /// `SwiftUICore.AnyTransition.offset(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "offset(_:)"))]
    pub fn offset(platform: Platform, offset: CgSize) -> AnyTransition {
        let _ = offset;
        platform.never()
    }

    /// `SwiftUICore.AnyTransition.offset(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "offset(x:y:)"))]
    pub fn offset_x_y(platform: Platform, x: f64, y: f64) -> AnyTransition {
        let _ = (x, y);
        platform.never()
    }

    /// `SwiftUICore.AnyTransition.move(edge:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "move(edge:)"))]
    pub fn move_(platform: Platform, edge: Edge) -> AnyTransition {
        let _ = edge;
        platform.never()
    }

    /// `SwiftUICore.AnyTransition.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "opacity"))]
    pub fn opacity(platform: Platform) -> AnyTransition {
        platform.never()
    }

    /// `SwiftUICore.AnyTransition.asymmetric(insertion:removal:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "asymmetric(insertion:removal:)")
    )]
    pub fn asymmetric(
        platform: Platform,
        insertion: &AnyTransition,
        removal: &AnyTransition,
    ) -> AnyTransition {
        let _ = (insertion, removal);
        platform.never()
    }

    /// `SwiftUICore.AnyTransition.slide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "slide"))]
    pub fn slide(platform: Platform) -> AnyTransition {
        platform.never()
    }

    /// `SwiftUICore.AnyTransition.push(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "push(from:)"))]
    pub fn push(platform: Platform, edge: Edge) -> AnyTransition {
        let _ = edge;
        platform.never()
    }

    /// `SwiftUICore.AnyTransition.animation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animation(_:)"))]
    pub fn animation(&self, animation: Option<&Animation>) -> AnyTransition {
        let _ = animation;
        match self.absent {}
    }

    /// `SwiftUICore.AnyTransition.combined(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "combined(with:)"))]
    pub fn combined(&self, other: &AnyTransition) -> AnyTransition {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUICore.AnyTransition.identity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identity"))]
    pub fn identity(platform: Platform) -> AnyTransition {
        platform.never()
    }
}

impl AnyTransition {
    /// `SwiftUICore.AnyTransition.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scale"))]
    pub fn scale(platform: Platform) -> AnyTransition {
        platform.never()
    }

    /// `SwiftUICore.AnyTransition.scale(scale:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "scale(scale:anchor:)"))]
    pub fn scale_scale_anchor(platform: Platform, scale: f64, anchor: &UnitPoint) -> AnyTransition {
        let _ = (scale, anchor);
        platform.never()
    }
}

/// `SwiftUICore.AnyView`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.AnyView"))]
pub struct AnyView {
    pub(crate) absent: Absent,
}

impl Clone for AnyView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.AttributeScopes.SwiftUIAttributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributeScopes.SwiftUIAttributes")
)]
pub struct AttributeScopesSwiftUiAttributes {
    pub(crate) absent: Absent,
}

impl Clone for AttributeScopesSwiftUiAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributeScopesSwiftUiAttributes {
    /// `SwiftUICore.AttributeScopes.SwiftUIAttributes.foundation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "foundation", module = "SwiftUICore")
    )]
    pub fn foundation(&self) -> AttributeScopesFoundationAttributes {
        match self.absent {}
    }
}

/// `SwiftUI.AutomaticControlGroupStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticControlGroupStyle")
)]
pub struct AutomaticControlGroupStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticControlGroupStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.AutomaticDisclosureGroupStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticDisclosureGroupStyle")
)]
pub struct AutomaticDisclosureGroupStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticDisclosureGroupStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticDisclosureGroupStyle {
    /// `SwiftUI.AutomaticDisclosureGroupStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AutomaticDisclosureGroupStyle {
        main.never()
    }
}

/// `SwiftUI.AutomaticFormStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticFormStyle")
)]
pub struct AutomaticFormStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticFormStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticFormStyle {
    /// `SwiftUI.AutomaticFormStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AutomaticFormStyle {
        platform.never()
    }
}

/// `SwiftUI.AutomaticHoverEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.AutomaticHoverEffect",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct AutomaticHoverEffect {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticHoverEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
