// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiControlState {
    /// `UIKit.UIControl.State.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal", main_actor))]
    pub fn normal(main: MainThread) -> UiControlState {
        main.never()
    }

    /// `UIKit.UIControl.State.highlighted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "highlighted", main_actor)
    )]
    pub fn highlighted(main: MainThread) -> UiControlState {
        main.never()
    }

    /// `UIKit.UIControl.State.disabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disabled", main_actor)
    )]
    pub fn disabled(main: MainThread) -> UiControlState {
        main.never()
    }

    /// `UIKit.UIControl.State.selected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selected", main_actor)
    )]
    pub fn selected(main: MainThread) -> UiControlState {
        main.never()
    }

    /// `UIKit.UIControl.State.focused`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "focused", main_actor)
    )]
    pub fn focused(main: MainThread) -> UiControlState {
        main.never()
    }

    /// `UIKit.UIControl.State.application`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "application", main_actor)
    )]
    pub fn application(main: MainThread) -> UiControlState {
        main.never()
    }

    /// `UIKit.UIControl.State.reserved`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "reserved", main_actor)
    )]
    pub fn reserved(main: MainThread) -> UiControlState {
        main.never()
    }
}

/// `UIKit.UICornerCurve`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UICornerCurve"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCornerCurve {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "circular"))]
    Circular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "continuous"))]
    Continuous,
}

/// `UIKit.UICubicTimingParameters`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICubicTimingParameters", main_actor)
)]
pub struct UiCubicTimingParameters {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCubicTimingParameters {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCubicTimingParameters {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICubicTimingParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCubicTimingParameters> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCubicTimingParameters) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCubicTimingParameters {
    /// `UIKit.UICubicTimingParameters.animationCurve`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationCurve"))]
    pub fn animation_curve(&self) -> UiViewAnimationCurve {
        match self.absent {}
    }

    /// `UIKit.UICubicTimingParameters.controlPoint1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlPoint1"))]
    pub fn control_point1(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UICubicTimingParameters.controlPoint2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlPoint2"))]
    pub fn control_point2(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UICubicTimingParameters.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCubicTimingParameters {
        main.never()
    }

    /// `UIKit.UICubicTimingParameters.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCubicTimingParameters> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICubicTimingParameters.init(animationCurve:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(animationCurve:)"))]
    pub fn with_animation_curve(
        main: MainThread,
        curve: UiViewAnimationCurve,
    ) -> UiCubicTimingParameters {
        let _ = curve;
        main.never()
    }

    /// `UIKit.UICubicTimingParameters.init(controlPoint1:controlPoint2:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(controlPoint1:controlPoint2:)")
    )]
    pub fn with_control_point1_control_point2(
        main: MainThread,
        point_1: CgPoint,
        point_2: CgPoint,
    ) -> UiCubicTimingParameters {
        let _ = (point_1, point_2);
        main.never()
    }
}

/// `UIKit.UIDataDetectorTypes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIDataDetectorTypes")
)]
pub struct UiDataDetectorTypes {
    pub(crate) absent: Absent,
}

impl Clone for UiDataDetectorTypes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
