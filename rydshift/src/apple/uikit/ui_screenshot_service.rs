// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIScreenshotService`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScreenshotService", main_actor)
)]
pub struct UiScreenshotService {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiScreenshotService {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiScreenshotService {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScreenshotService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiScreenshotService> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiScreenshotService) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiScreenshotService {
    /// `UIKit.UIScreenshotService.windowScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowScene"))]
    pub fn window_scene(&self) -> Option<UiWindowScene> {
        match self.absent {}
    }
}

/// `UIKit.UIScribbleInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScribbleInteraction", main_actor)
)]
pub struct UiScribbleInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiScribbleInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiScribbleInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScribbleInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiScribbleInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiScribbleInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiScribbleInteraction {
    /// `UIKit.UIScribbleInteraction.isHandlingWriting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHandlingWriting"))]
    pub fn is_handling_writing(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScribbleInteraction.isPencilInputExpected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isPencilInputExpected")
    )]
    pub fn is_pencil_input_expected(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UIScrollType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIScrollType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiScrollType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "discrete"))]
    Discrete,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "continuous"))]
    Continuous,
}

/// `UIKit.UIScrollTypeMask`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIScrollTypeMask"))]
pub struct UiScrollTypeMask {
    pub(crate) absent: Absent,
}

impl Clone for UiScrollTypeMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiScrollTypeMask {
    /// `UIKit.UIScrollTypeMask.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> UiScrollTypeMask {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIScrollTypeMask.discrete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "discrete"))]
    pub fn discrete(platform: Platform) -> UiScrollTypeMask {
        platform.never()
    }

    /// `UIKit.UIScrollTypeMask.continuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "continuous"))]
    pub fn continuous(platform: Platform) -> UiScrollTypeMask {
        platform.never()
    }

    /// `UIKit.UIScrollTypeMask.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> UiScrollTypeMask {
        platform.never()
    }
}

/// `UIKit.UIScrollView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScrollView", main_actor)
)]
pub struct UiScrollView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiScrollView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiScrollView {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScrollView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiScrollView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiScrollView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
