// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UIScreenshotService.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiScreenshotService {
        main.never()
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

impl UiScribbleInteraction {
    /// `UIKit.UIScribbleInteraction.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: &AnyUiScribbleInteractionDelegate,
    ) -> UiScribbleInteraction {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UIScribbleInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiScribbleInteractionDelegate> {
        match self.absent {}
    }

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

    /// `UIKit.UIScribbleInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiScribbleInteraction {
        main.never()
    }

    /// `UIKit.UIScribbleInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIScribbleInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIScribbleInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `any UIKit.UIScribbleInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIScribbleInteractionDelegate", main_actor)
)]
pub struct AnyUiScribbleInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiScribbleInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiScribbleInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiScribbleInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiScribbleInteractionDelegate {
    /// An object that conforms to `UIKit.UIScribbleInteractionDelegate` by `value`'s impl of `UiScribbleInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiScribbleInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiScribbleInteractionDelegate {
        let _ = value;
        main.never()
    }
}
