// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiToolTipInteraction {
    /// `UIKit.UIToolTipInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiToolTipInteractionDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolTipInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiToolTipInteractionDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolTipInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolTipInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolTipInteraction.defaultToolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultToolTip"))]
    pub fn default_tool_tip(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIToolTipInteraction.defaultToolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultToolTip", set))]
    pub fn set_default_tool_tip(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIToolTipInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiToolTipInteraction {
        main.never()
    }

    /// `UIKit.UIToolTipInteraction.init(defaultToolTip:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(defaultToolTip:)"))]
    pub fn with_default_tool_tip(main: MainThread, default_tool_tip: &str) -> UiToolTipInteraction {
        let _ = default_tool_tip;
        main.never()
    }

    /// `UIKit.UIToolTipInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIToolTipInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

impl UiToolTipInteraction {
    /// `UIKit.UIToolTipInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `any UIKit.UIToolTipInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIToolTipInteractionDelegate", main_actor)
)]
pub struct AnyUiToolTipInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiToolTipInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiToolTipInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiToolTipInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiToolTipInteractionDelegate {
    /// An object that conforms to `UIKit.UIToolTipInteractionDelegate` by `value`'s impl of `UiToolTipInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiToolTipInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiToolTipInteractionDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIToolTipInteractionDelegate`, which a type conforms to through an adapter: `AnyUiToolTipInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIToolTipInteractionDelegate")
)]
pub trait UiToolTipInteractionDelegate: Sized + 'static {
    optional_requirement!("toolTipInteraction(_:configurationAt:)" fn tool_tip_interaction(&self, main: MainThread, interaction: UiToolTipInteraction, point: CgPoint) -> Option<UiToolTipConfiguration>);
}

/// `UIKit.UIToolbar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIToolbar", main_actor))]
pub struct UiToolbar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiToolbar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiToolbar {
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

    /// The value, where `object` is a `UIKit.UIToolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiToolbar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiToolbar) -> bool {
        let _ = other;
        match self.absent {}
    }
}
