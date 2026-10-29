// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPencilHoverPose`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPencilHoverPose", main_actor)
)]
pub struct UiPencilHoverPose {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPencilHoverPose {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPencilHoverPose {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPencilHoverPose`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPencilHoverPose> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPencilHoverPose) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPencilHoverPose {
    /// `UIKit.UIPencilHoverPose.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.zOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zOffset"))]
    pub fn z_offset(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.azimuthAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "azimuthAngle"))]
    pub fn azimuth_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.azimuthUnitVector`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "azimuthUnitVector"))]
    pub fn azimuth_unit_vector(&self) -> CgVector {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.altitudeAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altitudeAngle"))]
    pub fn altitude_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.rollAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rollAngle"))]
    pub fn roll_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPencilHoverPose {
        main.never()
    }
}

/// `UIKit.UIPencilInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPencilInteraction", main_actor)
)]
pub struct UiPencilInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPencilInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPencilInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPencilInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPencilInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPencilInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPencilInteraction {
    /// `UIKit.UIPencilInteraction.preferredTapAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "preferredTapAction"))]
    pub fn preferred_tap_action(main: MainThread) -> UiPencilPreferredAction {
        main.never()
    }

    /// `UIKit.UIPencilInteraction.preferredSqueezeAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "preferredSqueezeAction")
    )]
    pub fn preferred_squeeze_action(main: MainThread) -> UiPencilPreferredAction {
        main.never()
    }

    /// `UIKit.UIPencilInteraction.prefersPencilOnlyDrawing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "prefersPencilOnlyDrawing")
    )]
    pub fn prefers_pencil_only_drawing(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIPencilInteraction.prefersHoverToolPreview`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "prefersHoverToolPreview")
    )]
    pub fn prefers_hover_tool_preview(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIPencilInteraction.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: &AnyUiPencilInteractionDelegate,
    ) -> UiPencilInteraction {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UIPencilInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPencilInteractionDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPencilInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPencilInteractionDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPencilInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPencilInteraction {
        main.never()
    }
}

impl UiPencilInteraction {
    /// `UIKit.UIPencilInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}
