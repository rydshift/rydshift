// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ButtonBorderShape {
    /// `SwiftUI.ButtonBorderShape.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ButtonBorderShape {
        platform.never()
    }

    /// `SwiftUI.ButtonBorderShape.capsule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "capsule"))]
    pub fn capsule(platform: Platform) -> ButtonBorderShape {
        platform.never()
    }

    /// `SwiftUI.ButtonBorderShape.roundedRectangle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "roundedRectangle"))]
    pub fn rounded_rectangle(platform: Platform) -> ButtonBorderShape {
        platform.never()
    }

    /// `SwiftUI.ButtonBorderShape.roundedRectangle(radius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "roundedRectangle(radius:)")
    )]
    pub fn rounded_rectangle_radius(platform: Platform, radius: f64) -> ButtonBorderShape {
        let _ = radius;
        platform.never()
    }

    /// `SwiftUI.ButtonBorderShape.circle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "circle"))]
    pub fn circle(platform: Platform) -> ButtonBorderShape {
        platform.never()
    }

    /// `SwiftUI.ButtonBorderShape.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }
}

/// `SwiftUI.ButtonMenuStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ButtonMenuStyle"))]
pub struct ButtonMenuStyle {
    pub(crate) absent: Absent,
}

impl Clone for ButtonMenuStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ButtonMenuStyle {
    /// `SwiftUI.ButtonMenuStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ButtonMenuStyle {
        platform.never()
    }
}

/// `SwiftUI.ButtonRepeatBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ButtonRepeatBehavior")
)]
pub struct ButtonRepeatBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ButtonRepeatBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ButtonRepeatBehavior {
    /// `SwiftUI.ButtonRepeatBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ButtonRepeatBehavior {
        platform.never()
    }

    /// `SwiftUI.ButtonRepeatBehavior.enabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enabled"))]
    pub fn enabled(platform: Platform) -> ButtonRepeatBehavior {
        platform.never()
    }

    /// `SwiftUI.ButtonRepeatBehavior.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> ButtonRepeatBehavior {
        platform.never()
    }

    /// `SwiftUI.ButtonRepeatBehavior.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.ButtonRole`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ButtonRole"))]
pub struct ButtonRole {
    pub(crate) absent: Absent,
}

impl Clone for ButtonRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ButtonRole {
    /// `SwiftUI.ButtonRole.destructive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destructive"))]
    pub fn destructive(platform: Platform) -> ButtonRole {
        platform.never()
    }

    /// `SwiftUI.ButtonRole.cancel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cancel"))]
    pub fn cancel(platform: Platform) -> ButtonRole {
        platform.never()
    }

    /// `SwiftUI.ButtonRole.confirm`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "confirm",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn confirm(platform: Platform, since: Since26_0) -> ButtonRole {
        let _ = since;
        platform.never()
    }

    /// `SwiftUI.ButtonRole.close`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "close",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn close(platform: Platform, since: Since26_0) -> ButtonRole {
        let _ = since;
        platform.never()
    }
}

/// `SwiftUI.ButtonStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ButtonStyleConfiguration")
)]
pub struct ButtonStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for ButtonStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ButtonStyleConfiguration {
    /// `SwiftUI.ButtonStyleConfiguration.role`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "role"))]
    pub fn role(&self) -> Option<ButtonRole> {
        match self.absent {}
    }

    /// `SwiftUI.ButtonStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> ButtonStyleConfigurationLabel {
        match self.absent {}
    }

    /// `SwiftUI.ButtonStyleConfiguration.isPressed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPressed"))]
    pub fn is_pressed(&self) -> bool {
        match self.absent {}
    }
}

/// `SwiftUI.ButtonStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ButtonStyleConfiguration.Label")
)]
pub struct ButtonStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for ButtonStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
