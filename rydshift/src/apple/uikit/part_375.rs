// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSwipeGestureRecognizerDirection {
    /// `UIKit.UISwipeGestureRecognizer.Direction.right`.
    pub const RIGHT: UiSwipeGestureRecognizerDirection = UiSwipeGestureRecognizerDirection(1);

    /// `UIKit.UISwipeGestureRecognizer.Direction.left`.
    pub const LEFT: UiSwipeGestureRecognizerDirection = UiSwipeGestureRecognizerDirection(2);

    /// `UIKit.UISwipeGestureRecognizer.Direction.up`.
    pub const UP: UiSwipeGestureRecognizerDirection = UiSwipeGestureRecognizerDirection(4);

    /// `UIKit.UISwipeGestureRecognizer.Direction.down`.
    pub const DOWN: UiSwipeGestureRecognizerDirection = UiSwipeGestureRecognizerDirection(8);
}

/// `UIKit.UISwitch`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UISwitch", main_actor))]
pub struct UiSwitch {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSwitch {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSwitch {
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

    /// The value, where `object` is a `UIKit.UISwitch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSwitch> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSwitch) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSwitch {
    /// `UIKit.UISwitch.onTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "onTintColor"))]
    pub fn on_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISwitch.onTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "onTintColor", set))]
    pub fn set_on_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwitch.thumbTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "thumbTintColor"))]
    pub fn thumb_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISwitch.thumbTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "thumbTintColor", set))]
    pub fn set_thumb_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwitch.onImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "onImage"))]
    pub fn on_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UISwitch.onImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "onImage", set))]
    pub fn set_on_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwitch.offImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offImage"))]
    pub fn off_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UISwitch.offImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offImage", set))]
    pub fn set_off_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwitch.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UISwitch.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSwitch {
    /// `UIKit.UISwitch.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> UiSwitchStyle {
        match self.absent {}
    }

    /// `UIKit.UISwitch.preferredStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredStyle"))]
    pub fn preferred_style(&self) -> UiSwitchStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UISwitch.preferredStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredStyle", set))]
    pub fn set_preferred_style(&self, value: UiSwitchStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwitch.isOn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOn"))]
    pub fn is_on(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISwitch.isOn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOn", set))]
    pub fn set_is_on(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwitch.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiSwitch {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UISwitch.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSwitch> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISwitch.setOn(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setOn(_:animated:)"))]
    pub fn set_on(&self, on: bool, animated: bool) {
        let _ = (on, animated);
        match self.absent {}
    }

    /// `UIKit.UISwitch.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiSwitch {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UISwitch.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSwitch {
        main.never()
    }
}

/// `UIKit.UISwitch.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UISwitch.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSwitchStyle(pub isize);
