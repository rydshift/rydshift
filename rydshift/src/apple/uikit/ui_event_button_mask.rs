// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIEvent.ButtonMask`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIEvent.ButtonMask"))]
pub struct UiEventButtonMask {
    pub(crate) absent: Absent,
}

impl Clone for UiEventButtonMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiEventButtonMask {
    /// `UIKit.UIEvent.ButtonMask.button(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "button(_:)", main_actor)
    )]
    pub fn button(main: MainThread, button_number: isize) -> UiEventButtonMask {
        let _ = button_number;
        main.never()
    }

    /// `UIKit.UIEvent.ButtonMask.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> UiEventButtonMask {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIEvent.ButtonMask.primary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "primary", main_actor)
    )]
    pub fn primary(main: MainThread) -> UiEventButtonMask {
        main.never()
    }

    /// `UIKit.UIEvent.ButtonMask.secondary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secondary", main_actor)
    )]
    pub fn secondary(main: MainThread) -> UiEventButtonMask {
        main.never()
    }
}

/// `UIKit.UIEvent.EventSubtype`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIEvent.EventSubtype"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiEventEventSubtype {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "motionShake"))]
    MotionShake,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "remoteControlPlay"))]
    RemoteControlPlay,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "remoteControlPause"))]
    RemoteControlPause,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "remoteControlStop"))]
    RemoteControlStop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "remoteControlTogglePlayPause"))]
    RemoteControlTogglePlayPause,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "remoteControlNextTrack"))]
    RemoteControlNextTrack,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "remoteControlPreviousTrack"))]
    RemoteControlPreviousTrack,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "remoteControlBeginSeekingBackward")
    )]
    RemoteControlBeginSeekingBackward,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "remoteControlEndSeekingBackward")
    )]
    RemoteControlEndSeekingBackward,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "remoteControlBeginSeekingForward")
    )]
    RemoteControlBeginSeekingForward,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "remoteControlEndSeekingForward")
    )]
    RemoteControlEndSeekingForward,
}

/// `UIKit.UIEvent.EventType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIEvent.EventType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiEventEventType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "touches"))]
    Touches,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "motion"))]
    Motion,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "remoteControl"))]
    RemoteControl,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "presses"))]
    Presses,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scroll"))]
    Scroll,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hover"))]
    Hover,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "transform"))]
    Transform,
}

/// `UIKit.UIFeedbackGenerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFeedbackGenerator", main_actor)
)]
pub struct UiFeedbackGenerator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFeedbackGenerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFeedbackGenerator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFeedbackGenerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFeedbackGenerator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFeedbackGenerator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFeedbackGenerator {
    /// `UIKit.UIFeedbackGenerator.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &UiView) -> UiFeedbackGenerator {
        let _ = view;
        main.never()
    }

    /// `UIKit.UIFeedbackGenerator.prepare()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare()"))]
    pub fn prepare(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFeedbackGenerator.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIFeedbackGenerator.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIFeedbackGenerator.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UIFieldBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFieldBehavior", main_actor)
)]
pub struct UiFieldBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFieldBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFieldBehavior {
    /// The value as a `UIKit.UIDynamicBehavior`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_dynamic_behavior(&self) -> UiDynamicBehavior {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFieldBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFieldBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFieldBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}
