// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// The platform's own conformance of `SwiftUI.HelpLink` to `SwiftUI.View`.
impl View for HelpLink {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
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

/// `SwiftUI.HierarchicalShapeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.HierarchicalShapeStyle")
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
    /// `SwiftUI.HierarchicalShapeStyle.primary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "primary"))]
    pub fn primary(platform: Platform) -> HierarchicalShapeStyle {
        platform.never()
    }

    /// `SwiftUI.HierarchicalShapeStyle.secondary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "secondary"))]
    pub fn secondary(platform: Platform) -> HierarchicalShapeStyle {
        platform.never()
    }

    /// `SwiftUI.HierarchicalShapeStyle.tertiary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tertiary"))]
    pub fn tertiary(platform: Platform) -> HierarchicalShapeStyle {
        platform.never()
    }

    /// `SwiftUI.HierarchicalShapeStyle.quaternary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "quaternary"))]
    pub fn quaternary(platform: Platform) -> HierarchicalShapeStyle {
        platform.never()
    }

    /// `SwiftUI.HierarchicalShapeStyle.quinary`.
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

/// `SwiftUI.HorizontalAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.HorizontalAlignment")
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

impl HorizontalAlignment {
    /// `SwiftUI.HorizontalAlignment.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> HorizontalAlignment {
        platform.never()
    }

    /// `SwiftUI.HorizontalAlignment.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "center"))]
    pub fn center(platform: Platform) -> HorizontalAlignment {
        platform.never()
    }

    /// `SwiftUI.HorizontalAlignment.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> HorizontalAlignment {
        platform.never()
    }

    /// `SwiftUI.HorizontalAlignment.listRowSeparatorLeading`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "listRowSeparatorLeading")
    )]
    pub fn list_row_separator_leading(platform: Platform) -> HorizontalAlignment {
        platform.never()
    }

    /// `SwiftUI.HorizontalAlignment.listRowSeparatorTrailing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "listRowSeparatorTrailing")
    )]
    pub fn list_row_separator_trailing(platform: Platform) -> HorizontalAlignment {
        platform.never()
    }
}
