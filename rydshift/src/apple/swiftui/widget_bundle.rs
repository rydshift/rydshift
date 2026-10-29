// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.WidgetBundle`, which a type conforms to itself.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.WidgetBundle"))]
pub trait WidgetBundle: Sized {
    /// `SwiftUI.WidgetBundle.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl Widget;

    /// `SwiftUI.WidgetBundle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "init()"))]
    fn new(main: MainThread) -> Self;
}

/// `some SwiftUI.WidgetBundle`: a value only Swift knows the type of.
#[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.WidgetBundle"))]
pub struct SomeWidgetBundle {
    absent: Absent,
}

/// The platform's own conformance of `some SwiftUI.WidgetBundle` to `SwiftUI.WidgetBundle`.
impl WidgetBundle for SomeWidgetBundle {
    fn body(&self, main: MainThread) -> impl Widget {
        let _ = self.absent;
        main.never::<SomeWidget>()
    }

    fn new(main: MainThread) -> Self {
        main.never()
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

impl WidgetBundleBuilder {
    /// `SwiftUI.WidgetBundleBuilder.buildBlock()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "buildBlock()"))]
    pub fn build_block(platform: Platform) -> SomeWidget {
        platform.never()
    }
}

/// `SwiftUI.WidgetConfiguration`, which a type conforms to itself.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "SwiftUI.WidgetConfiguration")
)]
pub trait WidgetConfiguration: Sized {
    /// `SwiftUI.WidgetConfiguration.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl WidgetConfiguration;
}

/// `some SwiftUI.WidgetConfiguration`: a value only Swift knows the type of.
#[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.WidgetConfiguration"))]
pub struct SomeWidgetConfiguration {
    absent: Absent,
}

/// The platform's own conformance of `some SwiftUI.WidgetConfiguration` to `SwiftUI.WidgetConfiguration`.
impl WidgetConfiguration for SomeWidgetConfiguration {
    fn body(&self, main: MainThread) -> impl WidgetConfiguration {
        let _ = self.absent;
        main.never::<SomeWidgetConfiguration>()
    }
}

/// `SwiftUI.Window`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.Window", available = "macOS 15.0")
)]
pub struct Window<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for Window<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Window` to `SwiftUI.Scene`.
impl<Content: View> Scene for Window<Content> {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = (self.absent, self.content);
        main.never::<SomeScene>()
    }
}

impl<Content: View> Window<Content> {
    /// `SwiftUI.Window.init(_:id:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(_:id:content:)",
            available = "macOS 15.0",
            builder = "content"
        )
    )]
    pub fn with_id_content_text(
        platform: Platform,
        title: &Text,
        id: &str,
        content: Content,
    ) -> Window<Content> {
        let _ = (title, id, content);
        platform.never()
    }

    /// `SwiftUI.Window.init(_:id:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(_:id:content:)",
            available = "macOS 15.0",
            builder = "content"
        )
    )]
    pub fn with_id_content_localized_string_key(
        platform: Platform,
        title_key: &LocalizedStringKey,
        id: &str,
        content: Content,
    ) -> Window<Content> {
        let _ = (title_key, id, content);
        platform.never()
    }

    /// `SwiftUI.Window.init(_:id:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(_:id:content:)",
            available = "macOS 15.0",
            builder = "content"
        )
    )]
    pub fn with_id_content_localized_string_resource(
        platform: Platform,
        title_resource: &LocalizedStringResource,
        id: &str,
        content: Content,
    ) -> Window<Content> {
        let _ = (title_resource, id, content);
        platform.never()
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
