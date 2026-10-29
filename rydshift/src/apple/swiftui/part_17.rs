// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Label: View> Button<Label> {
    /// `SwiftUI.Button.init(action:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(action:label:)",
            main_actor,
            callback = "main",
            builder = "label"
        )
    )]
    pub fn with_action_label(
        main: MainThread,
        action: Box<dyn FnMut()>,
        label: Label,
    ) -> Button<Label> {
        let _ = (action, label);
        main.never()
    }

    /// `SwiftUI.Button.init(role:action:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(role:action:label:)",
            main_actor,
            callback = "main",
            builder = "label"
        )
    )]
    pub fn with_role_action_label(
        main: MainThread,
        role: Option<&ButtonRole>,
        action: Box<dyn FnMut()>,
        label: Label,
    ) -> Button<Label> {
        let _ = (role, action, label);
        main.never()
    }
}

/// `SwiftUI.ButtonBorderShape`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ButtonBorderShape")
)]
pub struct ButtonBorderShape {
    pub(crate) absent: Absent,
}

impl Clone for ButtonBorderShape {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ButtonBorderShape` to `SwiftUI.View`.
impl View for ButtonBorderShape {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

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

    /// `SwiftUI.ButtonMenuStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &MenuStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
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
