// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.WindowGroup`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.WindowGroup"))]
pub struct WindowGroup<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for WindowGroup<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.WindowGroup` to `SwiftUI.Scene`.
impl<Content: View> Scene for WindowGroup<Content> {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = (self.absent, self.content);
        main.never::<SomeScene>()
    }
}

impl<Content: View> WindowGroup<Content> {
    /// `SwiftUI.WindowGroup.init(id:makeContent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(id:makeContent:)", builder = "makeContent")
    )]
    pub fn with_id_make_content_str_content(
        platform: Platform,
        id: &str,
        make_content: Content,
    ) -> WindowGroup<Content> {
        let _ = (id, make_content);
        platform.never()
    }

    /// `SwiftUI.WindowGroup.init(_:id:makeContent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:id:makeContent:)", builder = "makeContent")
    )]
    pub fn with_id_make_content_text_str_content(
        platform: Platform,
        title: &Text,
        id: &str,
        make_content: Content,
    ) -> WindowGroup<Content> {
        let _ = (title, id, make_content);
        platform.never()
    }

    /// `SwiftUI.WindowGroup.init(_:id:makeContent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:id:makeContent:)", builder = "makeContent")
    )]
    pub fn with_id_make_content_localized_string_key_str_content(
        platform: Platform,
        title_key: &LocalizedStringKey,
        id: &str,
        make_content: Content,
    ) -> WindowGroup<Content> {
        let _ = (title_key, id, make_content);
        platform.never()
    }

    /// `SwiftUI.WindowGroup.init(_:id:makeContent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:id:makeContent:)", builder = "makeContent")
    )]
    pub fn with_id_make_content_localized_string_resource_str_content(
        platform: Platform,
        title_resource: &LocalizedStringResource,
        id: &str,
        make_content: Content,
    ) -> WindowGroup<Content> {
        let _ = (title_resource, id, make_content);
        platform.never()
    }

    /// `SwiftUI.WindowGroup.init(makeContent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(makeContent:)", builder = "makeContent")
    )]
    pub fn with_make_content_content(
        platform: Platform,
        make_content: Content,
    ) -> WindowGroup<Content> {
        let _ = make_content;
        platform.never()
    }

    /// `SwiftUI.WindowGroup.init(_:makeContent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:makeContent:)", builder = "makeContent")
    )]
    pub fn with_make_content_text_content(
        platform: Platform,
        title: &Text,
        make_content: Content,
    ) -> WindowGroup<Content> {
        let _ = (title, make_content);
        platform.never()
    }

    /// `SwiftUI.WindowGroup.init(_:makeContent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:makeContent:)", builder = "makeContent")
    )]
    pub fn with_make_content_localized_string_key_content(
        platform: Platform,
        title_key: &LocalizedStringKey,
        make_content: Content,
    ) -> WindowGroup<Content> {
        let _ = (title_key, make_content);
        platform.never()
    }

    /// `SwiftUI.WindowGroup.init(_:makeContent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:makeContent:)", builder = "makeContent")
    )]
    pub fn with_make_content_localized_string_resource_content(
        platform: Platform,
        title_resource: &LocalizedStringResource,
        make_content: Content,
    ) -> WindowGroup<Content> {
        let _ = (title_resource, make_content);
        platform.never()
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
