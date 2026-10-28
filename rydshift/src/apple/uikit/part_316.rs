// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIScribbleInteractionDelegate`, which a type conforms to through an adapter: `AnyUiScribbleInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIScribbleInteractionDelegate")
)]
pub trait UiScribbleInteractionDelegate: Sized + 'static {
    optional_requirement!("scribbleInteraction(_:shouldBeginAt:)" fn scribble_interaction(&self, main: MainThread, interaction: UiScribbleInteraction, location: CgPoint) -> bool);
    optional_requirement!("scribbleInteractionDidFinishWriting(_:)" fn scribble_interaction_did_finish_writing(&self, main: MainThread, interaction: UiScribbleInteraction));
    optional_requirement!("scribbleInteractionShouldDelayFocus(_:)" fn scribble_interaction_should_delay_focus(&self, main: MainThread, interaction: UiScribbleInteraction) -> bool);
    optional_requirement!("scribbleInteractionWillBeginWriting(_:)" fn scribble_interaction_will_begin_writing(&self, main: MainThread, interaction: UiScribbleInteraction));
}

/// `UIKit.UIScrollType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIScrollType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiScrollType(pub usize);

impl UiScrollType {
    /// `UIKit.UIScrollType.discrete`.
    pub const DISCRETE: UiScrollType = UiScrollType(0);

    /// `UIKit.UIScrollType.continuous`.
    pub const CONTINUOUS: UiScrollType = UiScrollType(1);
}

/// `UIKit.UIScrollTypeMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIScrollTypeMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiScrollTypeMask(pub isize);

impl std::ops::BitOr for UiScrollTypeMask {
    type Output = UiScrollTypeMask;

    fn bitor(self, other: UiScrollTypeMask) -> UiScrollTypeMask {
        UiScrollTypeMask(self.0 | other.0)
    }
}

impl UiScrollTypeMask {
    /// `UIKit.UIScrollTypeMask.discrete`.
    pub const DISCRETE: UiScrollTypeMask = UiScrollTypeMask(1);

    /// `UIKit.UIScrollTypeMask.continuous`.
    pub const CONTINUOUS: UiScrollTypeMask = UiScrollTypeMask(2);

    /// `UIKit.UIScrollTypeMask.all`.
    pub const ALL: UiScrollTypeMask = UiScrollTypeMask(3);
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
