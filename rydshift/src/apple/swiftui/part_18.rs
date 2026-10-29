// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// The platform's own conformance of `SwiftUI.ButtonStyleConfiguration.Label` to `SwiftUI.View`.
impl View for ButtonStyleConfigurationLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.ButtonToggleStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ButtonToggleStyle")
)]
pub struct ButtonToggleStyle {
    pub(crate) absent: Absent,
}

impl Clone for ButtonToggleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ButtonToggleStyle {
    /// `SwiftUI.ButtonToggleStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ButtonToggleStyle {
        platform.never()
    }

    /// `SwiftUI.ButtonToggleStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &ToggleStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.Canvas`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Canvas"))]
pub struct Canvas<Symbols: View> {
    pub(crate) absent: Absent,
    symbols: PhantomData<Symbols>,
}

impl<Symbols: View> Clone for Canvas<Symbols> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.symbols;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Canvas` to `SwiftUI.View`.
impl<Symbols: View> View for Canvas<Symbols> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.symbols);
        main.never::<SomeView>()
    }
}

impl<Symbols: View> Canvas<Symbols> {
    /// `SwiftUI.Canvas.symbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbols"))]
    pub fn symbols(&self) -> Symbols {
        match self.absent {}
    }

    /// Sets `SwiftUI.Canvas.symbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbols", set))]
    pub fn set_symbols(&mut self, value: Symbols) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Canvas.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque"))]
    pub fn is_opaque(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.Canvas.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque", set))]
    pub fn set_is_opaque(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Canvas.colorMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorMode"))]
    pub fn color_mode(&self) -> ColorRenderingMode {
        match self.absent {}
    }

    /// Sets `SwiftUI.Canvas.colorMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorMode", set))]
    pub fn set_color_mode(&mut self, value: ColorRenderingMode) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Canvas.rendersAsynchronously`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rendersAsynchronously"))]
    pub fn renders_asynchronously(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.Canvas.rendersAsynchronously`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rendersAsynchronously", set)
    )]
    pub fn set_renders_asynchronously(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
