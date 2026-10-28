// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSwipeGestureRecognizer {
    /// `UIKit.UISwipeGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTouchesRequired"))]
    pub fn number_of_touches_required(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UISwipeGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "numberOfTouchesRequired", set)
    )]
    pub fn set_number_of_touches_required(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwipeGestureRecognizer.direction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "direction"))]
    pub fn direction(&self) -> UiSwipeGestureRecognizerDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UISwipeGestureRecognizer.direction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "direction", set))]
    pub fn set_direction(&self, value: &UiSwipeGestureRecognizerDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwipeGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSwipeGestureRecognizer {
        main.never()
    }

    /// `UIKit.UISwipeGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSwipeGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UISwipeGestureRecognizer.Direction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UISwipeGestureRecognizer.Direction")
)]
pub struct UiSwipeGestureRecognizerDirection {
    pub(crate) absent: Absent,
}

impl Clone for UiSwipeGestureRecognizerDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiSwipeGestureRecognizerDirection {
    /// `UIKit.UISwipeGestureRecognizer.Direction.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "right", main_actor))]
    pub fn right(main: MainThread) -> UiSwipeGestureRecognizerDirection {
        main.never()
    }

    /// `UIKit.UISwipeGestureRecognizer.Direction.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "left", main_actor))]
    pub fn left(main: MainThread) -> UiSwipeGestureRecognizerDirection {
        main.never()
    }

    /// `UIKit.UISwipeGestureRecognizer.Direction.up`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "up", main_actor))]
    pub fn up(main: MainThread) -> UiSwipeGestureRecognizerDirection {
        main.never()
    }

    /// `UIKit.UISwipeGestureRecognizer.Direction.down`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "down", main_actor))]
    pub fn down(main: MainThread) -> UiSwipeGestureRecognizerDirection {
        main.never()
    }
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
