// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISceneError`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UISceneError"))]
pub struct UiSceneError {
    pub(crate) absent: Absent,
}

impl Clone for UiSceneError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiSceneError {
    /// `Foundation.UISceneError.errorCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "errorCode"))]
    pub fn error_code(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UISceneError.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UISceneError.multipleScenesNotSupported`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "multipleScenesNotSupported")
    )]
    pub fn multiple_scenes_not_supported(platform: Platform) -> UiSceneErrorCode {
        platform.never()
    }

    /// `UIKit.UISceneError.requestDenied`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "requestDenied"))]
    pub fn request_denied(platform: Platform) -> UiSceneErrorCode {
        platform.never()
    }

    /// `UIKit.UISceneError.geometryRequestUnsupported`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "geometryRequestUnsupported")
    )]
    pub fn geometry_request_unsupported(platform: Platform) -> UiSceneErrorCode {
        platform.never()
    }

    /// `UIKit.UISceneError.geometryRequestDenied`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "geometryRequestDenied")
    )]
    pub fn geometry_request_denied(platform: Platform) -> UiSceneErrorCode {
        platform.never()
    }
}

/// `UIKit.UISceneError.Code`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UISceneError.Code"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSceneErrorCode(pub isize);

impl UiSceneErrorCode {
    /// `UIKit.UISceneError.Code.multipleScenesNotSupported`.
    pub const MULTIPLE_SCENES_NOT_SUPPORTED: UiSceneErrorCode = UiSceneErrorCode(0);

    /// `UIKit.UISceneError.Code.requestDenied`.
    pub const REQUEST_DENIED: UiSceneErrorCode = UiSceneErrorCode(1);

    /// `UIKit.UISceneError.Code.geometryRequestUnsupported`.
    pub const GEOMETRY_REQUEST_UNSUPPORTED: UiSceneErrorCode = UiSceneErrorCode(100);

    /// `UIKit.UISceneError.Code.geometryRequestDenied`.
    pub const GEOMETRY_REQUEST_DENIED: UiSceneErrorCode = UiSceneErrorCode(101);
}

/// `UIKit.UIScene.OpenExternalURLOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScene.OpenExternalURLOptions", main_actor)
)]
pub struct UiSceneOpenExternalUrlOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneOpenExternalUrlOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneOpenExternalUrlOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScene.OpenExternalURLOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneOpenExternalUrlOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneOpenExternalUrlOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneOpenExternalUrlOptions {
    /// `UIKit.UIScene.OpenExternalURLOptions.universalLinksOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "universalLinksOnly"))]
    pub fn universal_links_only(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScene.OpenExternalURLOptions.universalLinksOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "universalLinksOnly", set))]
    pub fn set_universal_links_only(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScene.OpenExternalURLOptions.eventAttribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "eventAttribution"))]
    pub fn event_attribution(&self) -> Option<UiEventAttribution> {
        match self.absent {}
    }

    /// Sets `UIKit.UIScene.OpenExternalURLOptions.eventAttribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "eventAttribution", set))]
    pub fn set_event_attribution(&self, value: Option<&UiEventAttribution>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScene.OpenExternalURLOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneOpenExternalUrlOptions {
        main.never()
    }
}

/// `UIKit.UIScene.OpenURLOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScene.OpenURLOptions", main_actor)
)]
pub struct UiSceneOpenUrlOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneOpenUrlOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneOpenUrlOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScene.OpenURLOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneOpenUrlOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneOpenUrlOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneOpenUrlOptions {
    /// `UIKit.UIScene.OpenURLOptions.sourceApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceApplication"))]
    pub fn source_application(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIScene.OpenURLOptions.openInPlace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "openInPlace"))]
    pub fn open_in_place(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScene.OpenURLOptions.eventAttribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "eventAttribution"))]
    pub fn event_attribution(&self) -> Option<UiEventAttribution> {
        match self.absent {}
    }

    /// `UIKit.UIScene.OpenURLOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneOpenUrlOptions {
        main.never()
    }
}
