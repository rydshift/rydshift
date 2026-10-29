// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl WheelPickerStyle {
    /// `SwiftUI.WheelPickerStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> WheelPickerStyle {
        platform.never()
    }
}

/// `SwiftUI.WidgetBundleBuilder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WidgetBundleBuilder")
)]
pub struct WidgetBundleBuilder {
    pub(crate) absent: Absent,
}

impl Clone for WidgetBundleBuilder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.WindowBackgroundShapeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowBackgroundShapeStyle")
)]
pub struct WindowBackgroundShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for WindowBackgroundShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowBackgroundShapeStyle {
    /// `SwiftUI.WindowBackgroundShapeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> WindowBackgroundShapeStyle {
        platform.never()
    }
}

/// `SwiftUI.WindowDragGesture`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowDragGesture", available = "macOS 15.0")
)]
pub struct WindowDragGesture {
    pub(crate) absent: Absent,
}

impl Clone for WindowDragGesture {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowDragGesture {
    /// `SwiftUI.WindowDragGesture.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> WindowDragGesture {
        platform.never()
    }
}

/// `SwiftUI.WindowDragGesture.Value`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.WindowDragGesture.Value",
        available = "macOS 15.0"
    )
)]
pub struct WindowDragGestureValue {
    pub(crate) absent: Absent,
}

impl Clone for WindowDragGestureValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.WindowIdealSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowIdealSize", available = "macOS 15.0")
)]
pub struct WindowIdealSize {
    pub(crate) absent: Absent,
}

impl Clone for WindowIdealSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowIdealSize {
    /// `SwiftUI.WindowIdealSize.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "automatic", available = "macOS 15.0")
    )]
    pub fn automatic(platform: Platform) -> WindowIdealSize {
        platform.never()
    }

    /// `SwiftUI.WindowIdealSize.fitToContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fitToContent", available = "macOS 15.0")
    )]
    pub fn fit_to_content(platform: Platform) -> WindowIdealSize {
        platform.never()
    }

    /// `SwiftUI.WindowIdealSize.maximum`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "maximum", available = "macOS 15.0")
    )]
    pub fn maximum(platform: Platform) -> WindowIdealSize {
        platform.never()
    }
}

/// `SwiftUI.WindowInteractionBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.WindowInteractionBehavior",
        available = "macOS 15.0"
    )
)]
pub struct WindowInteractionBehavior {
    pub(crate) absent: Absent,
}

impl Clone for WindowInteractionBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowInteractionBehavior {
    /// `SwiftUI.WindowInteractionBehavior.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "automatic", available = "macOS 15.0")
    )]
    pub fn automatic(platform: Platform) -> WindowInteractionBehavior {
        platform.never()
    }

    /// `SwiftUI.WindowInteractionBehavior.enabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "enabled", available = "macOS 15.0")
    )]
    pub fn enabled(platform: Platform) -> WindowInteractionBehavior {
        platform.never()
    }

    /// `SwiftUI.WindowInteractionBehavior.disabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disabled", available = "macOS 15.0")
    )]
    pub fn disabled(platform: Platform) -> WindowInteractionBehavior {
        platform.never()
    }
}

/// `SwiftUI.WindowLayoutRoot`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowLayoutRoot", available = "macOS 15.0")
)]
pub struct WindowLayoutRoot {
    pub(crate) absent: Absent,
}

impl Clone for WindowLayoutRoot {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowLayoutRoot {
    /// `SwiftUI.WindowLayoutRoot.sizeThatFits(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "sizeThatFits(_:)", available = "macOS 15.0")
    )]
    pub fn size_that_fits(&self, proposal: &ProposedViewSize) -> CgSize {
        let _ = proposal;
        match self.absent {}
    }
}
