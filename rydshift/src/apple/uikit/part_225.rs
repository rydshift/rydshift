// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPointerAccessory {
    /// `UIKit.UIPointerAccessory.arrow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "arrow(_:)"))]
    pub fn arrow(main: MainThread, position: &UiPointerAccessoryPosition) -> UiPointerAccessory {
        let _ = position;
        main.never()
    }

    /// `UIKit.UIPointerAccessory.orientationMatchesAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientationMatchesAngle"))]
    pub fn orientation_matches_angle(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPointerAccessory.orientationMatchesAngle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "orientationMatchesAngle", set)
    )]
    pub fn set_orientation_matches_angle(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIPointerAccessory.Position`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIPointerAccessory.Position")
)]
pub struct UiPointerAccessoryPosition {
    pub(crate) absent: Absent,
}

impl Clone for UiPointerAccessoryPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPointerAccessoryPosition {
    /// `UIKit.UIPointerAccessory.Position.defaultOffset`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultOffset", main_actor)
    )]
    pub fn default_offset(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UIPointerAccessory.Position.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset", main_actor))]
    pub fn offset(&self, main: MainThread) -> f64 {
        main.never()
    }

    /// Sets `UIKit.UIPointerAccessory.Position.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset", set, main_actor))]
    pub fn set_offset(&mut self, main: MainThread, value: f64) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIPointerAccessory.Position.angle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "angle", main_actor))]
    pub fn angle(&self, main: MainThread) -> f64 {
        main.never()
    }

    /// Sets `UIKit.UIPointerAccessory.Position.angle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "angle", set, main_actor))]
    pub fn set_angle(&mut self, main: MainThread, value: f64) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIPointerAccessory.Position.init(offset:angle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(offset:angle:)", main_actor)
    )]
    pub fn with_offset_angle(
        main: MainThread,
        offset: f64,
        angle: f64,
    ) -> UiPointerAccessoryPosition {
        let _ = (offset, angle);
        main.never()
    }

    /// `UIKit.UIPointerAccessory.Position.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top", main_actor))]
    pub fn top(main: MainThread) -> UiPointerAccessoryPosition {
        main.never()
    }

    /// `UIKit.UIPointerAccessory.Position.topRight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "topRight", main_actor)
    )]
    pub fn top_right(main: MainThread) -> UiPointerAccessoryPosition {
        main.never()
    }

    /// `UIKit.UIPointerAccessory.Position.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "right", main_actor))]
    pub fn right(main: MainThread) -> UiPointerAccessoryPosition {
        main.never()
    }

    /// `UIKit.UIPointerAccessory.Position.bottomRight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "bottomRight", main_actor)
    )]
    pub fn bottom_right(main: MainThread) -> UiPointerAccessoryPosition {
        main.never()
    }
}

impl UiPointerAccessoryPosition {
    /// `UIKit.UIPointerAccessory.Position.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom", main_actor))]
    pub fn bottom(main: MainThread) -> UiPointerAccessoryPosition {
        main.never()
    }

    /// `UIKit.UIPointerAccessory.Position.bottomLeft`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "bottomLeft", main_actor)
    )]
    pub fn bottom_left(main: MainThread) -> UiPointerAccessoryPosition {
        main.never()
    }

    /// `UIKit.UIPointerAccessory.Position.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "left", main_actor))]
    pub fn left(main: MainThread) -> UiPointerAccessoryPosition {
        main.never()
    }

    /// `UIKit.UIPointerAccessory.Position.topLeft`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "topLeft", main_actor)
    )]
    pub fn top_left(main: MainThread) -> UiPointerAccessoryPosition {
        main.never()
    }
}

/// `UIKit.UIPointerEffect.TintMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPointerEffect.TintMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPointerEffectTintMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "overlay"))]
    Overlay,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "underlay"))]
    Underlay,
}

/// `UIKit.UIPointerInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerInteraction", main_actor)
)]
pub struct UiPointerInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPointerInteraction {
    /// `UIKit.UIPointerInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPointerInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPointerInteraction.invalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
    pub fn invalidate(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPointerInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPointerInteraction {
        main.never()
    }
}
