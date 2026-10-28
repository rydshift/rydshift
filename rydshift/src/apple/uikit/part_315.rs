// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiScreenReferenceDisplayModeStatus {
    /// `UIKit.UIScreen.ReferenceDisplayModeStatus.notSupported`.
    pub const NOT_SUPPORTED: UiScreenReferenceDisplayModeStatus =
        UiScreenReferenceDisplayModeStatus(0);

    /// `UIKit.UIScreen.ReferenceDisplayModeStatus.notEnabled`.
    pub const NOT_ENABLED: UiScreenReferenceDisplayModeStatus =
        UiScreenReferenceDisplayModeStatus(1);

    /// `UIKit.UIScreen.ReferenceDisplayModeStatus.limited`.
    pub const LIMITED: UiScreenReferenceDisplayModeStatus = UiScreenReferenceDisplayModeStatus(2);

    /// `UIKit.UIScreen.ReferenceDisplayModeStatus.enabled`.
    pub const ENABLED: UiScreenReferenceDisplayModeStatus = UiScreenReferenceDisplayModeStatus(3);
}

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
    /// `UIKit.UIScreenshotService.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiScreenshotServiceDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIScreenshotService.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiScreenshotServiceDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScreenshotService.windowScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowScene"))]
    pub fn window_scene(&self) -> Option<UiWindowScene> {
        match self.absent {}
    }
}

/// `any UIKit.UIScreenshotServiceDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIScreenshotServiceDelegate", main_actor)
)]
pub struct AnyUiScreenshotServiceDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiScreenshotServiceDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiScreenshotServiceDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiScreenshotServiceDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiScreenshotServiceDelegate {
    /// An object that conforms to `UIKit.UIScreenshotServiceDelegate` by `value`'s impl of `UiScreenshotServiceDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiScreenshotServiceDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiScreenshotServiceDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIScreenshotServiceDelegate`, which a type conforms to through an adapter: `AnyUiScreenshotServiceDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIScreenshotServiceDelegate")
)]
pub trait UiScreenshotServiceDelegate: Sized + 'static {}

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
