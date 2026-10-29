// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.ToolbarContent`, which a type conforms to itself.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.ToolbarContent"))]
pub trait ToolbarContent: Sized {
    /// `SwiftUI.ToolbarContent.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl ToolbarContent;

    /// `SwiftUI.ToolbarContent.hidden(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "hidden(_:)", available = "macOS 15.0")
    )]
    fn hidden(self, platform: Platform, hidden: bool) -> SomeToolbarContent {
        let _ = hidden;
        platform.never()
    }

    /// `SwiftUI.ToolbarContent.sharedBackgroundVisibility(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "sharedBackgroundVisibility(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn shared_background_visibility(
        self,
        platform: Platform,
        since: Since26_0,
        visibility: Visibility,
    ) -> SomeToolbarContent {
        let _ = (since, visibility);
        platform.never()
    }
}

/// `some SwiftUI.ToolbarContent`: a value only Swift knows the type of.
#[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.ToolbarContent"))]
pub struct SomeToolbarContent {
    absent: Absent,
}

/// The platform's own conformance of `some SwiftUI.ToolbarContent` to `SwiftUI.ToolbarContent`.
impl ToolbarContent for SomeToolbarContent {
    fn body(&self, main: MainThread) -> impl ToolbarContent {
        let _ = self.absent;
        main.never::<SomeToolbarContent>()
    }
}

/// `SwiftUI.ToolbarContentBuilder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarContentBuilder")
)]
pub struct ToolbarContentBuilder {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarContentBuilder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.ToolbarCustomizationBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarCustomizationBehavior")
)]
pub struct ToolbarCustomizationBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarCustomizationBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarCustomizationBehavior {
    /// `SwiftUI.ToolbarCustomizationBehavior.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> ToolbarCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.ToolbarCustomizationBehavior.reorderable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "reorderable"))]
    pub fn reorderable(platform: Platform) -> ToolbarCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.ToolbarCustomizationBehavior.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> ToolbarCustomizationBehavior {
        platform.never()
    }
}

/// `SwiftUI.ToolbarCustomizationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarCustomizationOptions")
)]
pub struct ToolbarCustomizationOptions {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarCustomizationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarCustomizationOptions {
    /// `SwiftUI.ToolbarCustomizationOptions.alwaysAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alwaysAvailable"))]
    pub fn always_available(platform: Platform) -> ToolbarCustomizationOptions {
        platform.never()
    }

    /// `SwiftUI.ToolbarCustomizationOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUI.ToolbarCustomizationOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue", set))]
    pub fn set_raw_value(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ToolbarCustomizationOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> ToolbarCustomizationOptions {
        let _ = raw_value;
        platform.never()
    }
}

/// `SwiftUI.ToolbarDefaultItemKind`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarDefaultItemKind")
)]
pub struct ToolbarDefaultItemKind {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarDefaultItemKind {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarDefaultItemKind {
    /// `SwiftUI.ToolbarDefaultItemKind.sidebarToggle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sidebarToggle"))]
    pub fn sidebar_toggle(platform: Platform) -> ToolbarDefaultItemKind {
        platform.never()
    }

    /// `SwiftUI.ToolbarDefaultItemKind.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title"))]
    pub fn title(platform: Platform) -> ToolbarDefaultItemKind {
        platform.never()
    }

    /// `SwiftUI.ToolbarDefaultItemKind.search`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "search",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn search(platform: Platform, since: Since26_0) -> ToolbarDefaultItemKind {
        let _ = since;
        platform.never()
    }
}

/// `SwiftUI.ToolbarItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ToolbarItem"))]
pub struct ToolbarItem<ID, Content: View> {
    pub(crate) absent: Absent,
    id: PhantomData<ID>,
    content: PhantomData<Content>,
}

impl<ID, Content: View> Clone for ToolbarItem<ID, Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.id, self.content);
        match self.absent {}
    }
}

/// `SwiftUI.ToolbarItemGroup`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ToolbarItemGroup"))]
pub struct ToolbarItemGroup<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for ToolbarItemGroup<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ToolbarItemGroup` to `SwiftUI.ToolbarContent`.
impl<Content: View> ToolbarContent for ToolbarItemGroup<Content> {
    fn body(&self, main: MainThread) -> impl ToolbarContent {
        let _ = (self.absent, self.content);
        main.never::<SomeToolbarContent>()
    }
}
