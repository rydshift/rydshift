// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.HStackLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.HStackLayout"))]
pub struct HStackLayout {
    pub(crate) absent: Absent,
}

impl Clone for HStackLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HStackLayout {
    /// `SwiftUICore.HStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> VerticalAlignment {
        match self.absent {}
    }

    /// Sets `SwiftUICore.HStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: &VerticalAlignment) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.HandGestureShortcut`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.HandGestureShortcut")
)]
pub struct HandGestureShortcut {
    pub(crate) absent: Absent,
}

impl Clone for HandGestureShortcut {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HandGestureShortcut {
    /// `SwiftUI.HandGestureShortcut.primaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "primaryAction"))]
    pub fn primary_action(platform: Platform) -> HandGestureShortcut {
        platform.never()
    }
}

/// `SwiftUI.HelpLink`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.HelpLink", available = "macOS 15.0")
)]
pub struct HelpLink {
    pub(crate) absent: Absent,
}

impl Clone for HelpLink {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HelpLink {
    /// `SwiftUI.HelpLink.init(destination:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(destination:)", available = "macOS 15.0")
    )]
    pub fn with_destination(platform: Platform, destination: &Url) -> HelpLink {
        let _ = destination;
        platform.never()
    }
}

/// `SwiftUI.HiddenTitleBarWindowStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.HiddenTitleBarWindowStyle",
        available = "macOS 15.0"
    )
)]
pub struct HiddenTitleBarWindowStyle {
    pub(crate) absent: Absent,
}

impl Clone for HiddenTitleBarWindowStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HiddenTitleBarWindowStyle {
    /// `SwiftUI.HiddenTitleBarWindowStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> HiddenTitleBarWindowStyle {
        platform.never()
    }
}

/// `SwiftUICore.HierarchicalShapeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.HierarchicalShapeStyle")
)]
pub struct HierarchicalShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for HierarchicalShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HierarchicalShapeStyle {
    /// `SwiftUICore.HierarchicalShapeStyle.primary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "primary"))]
    pub fn primary(platform: Platform) -> HierarchicalShapeStyle {
        platform.never()
    }

    /// `SwiftUICore.HierarchicalShapeStyle.secondary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "secondary"))]
    pub fn secondary(platform: Platform) -> HierarchicalShapeStyle {
        platform.never()
    }

    /// `SwiftUICore.HierarchicalShapeStyle.tertiary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tertiary"))]
    pub fn tertiary(platform: Platform) -> HierarchicalShapeStyle {
        platform.never()
    }

    /// `SwiftUICore.HierarchicalShapeStyle.quaternary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "quaternary"))]
    pub fn quaternary(platform: Platform) -> HierarchicalShapeStyle {
        platform.never()
    }

    /// `SwiftUICore.HierarchicalShapeStyle.quinary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "quinary"))]
    pub fn quinary(platform: Platform) -> HierarchicalShapeStyle {
        platform.never()
    }
}

/// `SwiftUI.HighlightHoverEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.HighlightHoverEffect",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct HighlightHoverEffect {
    pub(crate) absent: Absent,
}

impl Clone for HighlightHoverEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HighlightHoverEffect {
    /// `SwiftUI.HighlightHoverEffect.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> HighlightHoverEffect {
        platform.never()
    }
}

/// `SwiftUICore.HorizontalAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.HorizontalAlignment")
)]
pub struct HorizontalAlignment {
    pub(crate) absent: Absent,
}

impl Clone for HorizontalAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
