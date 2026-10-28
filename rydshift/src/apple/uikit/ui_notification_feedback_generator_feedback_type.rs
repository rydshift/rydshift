// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UINotificationFeedbackGenerator.FeedbackType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UINotificationFeedbackGenerator.FeedbackType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiNotificationFeedbackGeneratorFeedbackType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "success"))]
    Success,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "warning"))]
    Warning,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "error"))]
    Error,
}

/// `UIKit.UIOffset`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIOffset"))]
pub struct UiOffset {
    pub(crate) absent: Absent,
}

impl Clone for UiOffset {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiOffset {
    /// `UIKit.UIOffset.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiOffset {
        platform.never()
    }

    /// `UIKit.UIOffset.horizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontal"))]
    pub fn horizontal(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIOffset.horizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontal", set))]
    pub fn set_horizontal(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIOffset.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "vertical"))]
    pub fn vertical(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIOffset.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "vertical", set))]
    pub fn set_vertical(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIOffset.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> UiOffset {
        platform.never()
    }
}

/// `UIKit.UIOpenURLContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIOpenURLContext", main_actor)
)]
pub struct UiOpenUrlContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiOpenUrlContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiOpenUrlContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIOpenURLContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiOpenUrlContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiOpenUrlContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiOpenUrlContext {
    /// `UIKit.UIOpenURLContext.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Url {
        match self.absent {}
    }

    /// `UIKit.UIOpenURLContext.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> UiSceneOpenUrlOptions {
        match self.absent {}
    }
}

/// `UIKit.UIPageControl`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPageControl", main_actor)
)]
pub struct UiPageControl {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPageControl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPageControl {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UIPageControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPageControl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPageControl) -> bool {
        let _ = other;
        match self.absent {}
    }
}
