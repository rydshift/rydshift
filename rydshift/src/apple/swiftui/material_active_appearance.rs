// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.MaterialActiveAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MaterialActiveAppearance")
)]
pub struct MaterialActiveAppearance {
    pub(crate) absent: Absent,
}

impl Clone for MaterialActiveAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MaterialActiveAppearance {
    /// `SwiftUI.MaterialActiveAppearance.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> MaterialActiveAppearance {
        platform.never()
    }

    /// `SwiftUI.MaterialActiveAppearance.active`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "active"))]
    pub fn active(platform: Platform) -> MaterialActiveAppearance {
        platform.never()
    }

    /// `SwiftUI.MaterialActiveAppearance.inactive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inactive", available = "macOS 15.0")
    )]
    pub fn inactive(platform: Platform) -> MaterialActiveAppearance {
        platform.never()
    }

    /// `SwiftUI.MaterialActiveAppearance.matchWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "matchWindow"))]
    pub fn match_window(platform: Platform) -> MaterialActiveAppearance {
        platform.never()
    }
}

/// `SwiftUI.Menu`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Menu"))]
pub struct Menu<Label: View, Content: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
    content: PhantomData<Content>,
}

impl<Label: View, Content: View> Clone for Menu<Label, Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.label, self.content);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Menu` to `SwiftUI.View`.
impl<Label: View, Content: View> View for Menu<Label, Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label, self.content);
        main.never::<SomeView>()
    }
}

impl<Label: View, Content: View> Menu<Label, Content> {
    /// `SwiftUI.Menu.init(content:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(content:label:)",
            builder = "content",
            builder = "label"
        )
    )]
    pub fn with_content_label(
        platform: Platform,
        content: Content,
        label: Label,
    ) -> Menu<Label, Content> {
        let _ = (content, label);
        platform.never()
    }
}

/// `SwiftUI.MenuActionDismissBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuActionDismissBehavior")
)]
pub struct MenuActionDismissBehavior {
    pub(crate) absent: Absent,
}

impl Clone for MenuActionDismissBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MenuActionDismissBehavior {
    /// `SwiftUI.MenuActionDismissBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> MenuActionDismissBehavior {
        platform.never()
    }

    /// `SwiftUI.MenuActionDismissBehavior.enabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enabled"))]
    pub fn enabled(platform: Platform) -> MenuActionDismissBehavior {
        platform.never()
    }

    /// `SwiftUI.MenuActionDismissBehavior.disabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "disabled",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn disabled(platform: Platform) -> MenuActionDismissBehavior {
        platform.never()
    }
}

/// `SwiftUI.MenuBarExtra`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuBarExtra", available = "macOS 15.0")
)]
pub struct MenuBarExtra<Label: View, Content: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
    content: PhantomData<Content>,
}

impl<Label: View, Content: View> Clone for MenuBarExtra<Label, Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.label, self.content);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.MenuBarExtra` to `SwiftUI.Scene`.
impl<Label: View, Content: View> Scene for MenuBarExtra<Label, Content> {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = (self.absent, self.label, self.content);
        main.never::<SomeScene>()
    }
}

impl<Label: View, Content: View> MenuBarExtra<Label, Content> {
    /// `SwiftUI.MenuBarExtra.init(isInserted:content:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(isInserted:content:label:)",
            available = "macOS 15.0",
            builder = "content",
            builder = "label"
        )
    )]
    pub fn with_is_inserted_content_label(
        platform: Platform,
        is_inserted: &Binding<bool>,
        content: Content,
        label: Label,
    ) -> MenuBarExtra<Label, Content> {
        let _ = (is_inserted, content, label);
        platform.never()
    }

    /// `SwiftUI.MenuBarExtra.init(content:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(content:label:)",
            available = "macOS 15.0",
            builder = "content",
            builder = "label"
        )
    )]
    pub fn with_content_label(
        platform: Platform,
        content: Content,
        label: Label,
    ) -> MenuBarExtra<Label, Content> {
        let _ = (content, label);
        platform.never()
    }
}

/// `SwiftUI.MenuControlGroupStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuControlGroupStyle")
)]
pub struct MenuControlGroupStyle {
    pub(crate) absent: Absent,
}

impl Clone for MenuControlGroupStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
