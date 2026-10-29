// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UnitPoint {
    /// `SwiftUI.UnitPoint.x`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "x"))]
    pub fn x(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.UnitPoint.x`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "x", set))]
    pub fn set_x(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.UnitPoint.y`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "y"))]
    pub fn y(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.UnitPoint.y`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "y", set))]
    pub fn set_y(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.UnitPoint.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUI.UnitPoint.init(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(x:y:)"))]
    pub fn with_x_y(platform: Platform, x: f64, y: f64) -> UnitPoint {
        let _ = (x, y);
        platform.never()
    }

    /// `SwiftUI.UnitPoint.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUI.UnitPoint.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "center"))]
    pub fn center(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUI.UnitPoint.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUI.UnitPoint.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> UnitPoint {
        platform.never()
    }
}

impl UnitPoint {
    /// `SwiftUI.UnitPoint.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUI.UnitPoint.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUI.UnitPoint.topLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topLeading"))]
    pub fn top_leading(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUI.UnitPoint.topTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topTrailing"))]
    pub fn top_trailing(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUI.UnitPoint.bottomLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomLeading"))]
    pub fn bottom_leading(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUI.UnitPoint.bottomTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomTrailing"))]
    pub fn bottom_trailing(platform: Platform) -> UnitPoint {
        platform.never()
    }

    /// `SwiftUI.UnitPoint.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.UserInterfaceSizeClass`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUI.UserInterfaceSizeClass")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UserInterfaceSizeClass {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compact"))]
    Compact,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
}

/// `SwiftUI.UtilityWindow`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.UtilityWindow", available = "macOS 15.0")
)]
pub struct UtilityWindow<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for UtilityWindow<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.UtilityWindow` to `SwiftUI.Scene`.
impl<Content: View> Scene for UtilityWindow<Content> {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = (self.absent, self.content);
        main.never::<SomeScene>()
    }
}

impl<Content: View> UtilityWindow<Content> {
    /// `SwiftUI.UtilityWindow.init(_:id:content:)`.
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
    ) -> UtilityWindow<Content> {
        let _ = (title, id, content);
        platform.never()
    }

    /// `SwiftUI.UtilityWindow.init(_:id:content:)`.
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
    ) -> UtilityWindow<Content> {
        let _ = (title_key, id, content);
        platform.never()
    }

    /// `SwiftUI.UtilityWindow.init(_:id:content:)`.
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
    ) -> UtilityWindow<Content> {
        let _ = (title_resource, id, content);
        platform.never()
    }
}
