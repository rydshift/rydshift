// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DefaultFocusEvaluationPriority {
    /// `SwiftUI.DefaultFocusEvaluationPriority.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> DefaultFocusEvaluationPriority {
        platform.never()
    }

    /// `SwiftUI.DefaultFocusEvaluationPriority.userInitiated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "userInitiated"))]
    pub fn user_initiated(platform: Platform) -> DefaultFocusEvaluationPriority {
        platform.never()
    }
}

/// `SwiftUI.DefaultGaugeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultGaugeStyle")
)]
pub struct DefaultGaugeStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultGaugeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultGaugeStyle {
    /// `SwiftUI.DefaultGaugeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> DefaultGaugeStyle {
        main.never()
    }

    /// `SwiftUI.DefaultGaugeStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &GaugeStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.DefaultGroupBoxStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultGroupBoxStyle")
)]
pub struct DefaultGroupBoxStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultGroupBoxStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultGroupBoxStyle {
    /// `SwiftUI.DefaultGroupBoxStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultGroupBoxStyle {
        platform.never()
    }

    /// `SwiftUI.DefaultGroupBoxStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &GroupBoxStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.DefaultLabelStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultLabelStyle")
)]
pub struct DefaultLabelStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultLabelStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultLabelStyle {
    /// `SwiftUI.DefaultLabelStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultLabelStyle {
        platform.never()
    }

    /// `SwiftUI.DefaultLabelStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &LabelStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.DefaultListStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DefaultListStyle"))]
pub struct DefaultListStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultListStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultListStyle {
    /// `SwiftUI.DefaultListStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultListStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultMenuStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DefaultMenuStyle"))]
pub struct DefaultMenuStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultMenuStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultMenuStyle {
    /// `SwiftUI.DefaultMenuStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultMenuStyle {
        platform.never()
    }

    /// `SwiftUI.DefaultMenuStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &MenuStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.DefaultPickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultPickerStyle")
)]
pub struct DefaultPickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultPickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultPickerStyle {
    /// `SwiftUI.DefaultPickerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultPickerStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultProgressViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultProgressViewStyle")
)]
pub struct DefaultProgressViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultProgressViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
