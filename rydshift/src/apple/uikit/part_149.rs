// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiColorPickerViewController {
    /// `UIKit.UIColorPickerViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiColorPickerViewController {
        main.never()
    }

    /// `UIKit.UIColorPickerViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiColorPickerViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIColorPickerViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiColorPickerViewController> {
        let _ = coder;
        main.never()
    }
}

/// `any UIKit.UIColorPickerViewControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIColorPickerViewControllerDelegate", main_actor)
)]
pub struct AnyUiColorPickerViewControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiColorPickerViewControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiColorPickerViewControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiColorPickerViewControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiColorPickerViewControllerDelegate {
    /// An object that conforms to `UIKit.UIColorPickerViewControllerDelegate` by `value`'s impl of `UiColorPickerViewControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiColorPickerViewControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiColorPickerViewControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIColorPickerViewControllerDelegate`, which a type conforms to through an adapter: `AnyUiColorPickerViewControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIColorPickerViewControllerDelegate")
)]
pub trait UiColorPickerViewControllerDelegate: Sized + 'static {
    /// `UIKit.UIColorPickerViewControllerDelegate.colorPickerViewController(_:didSelect:continuously:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "colorPickerViewController(_:didSelect:continuously:)")
    )]
    fn color_picker_view_controller(
        &self,
        main: MainThread,
        view_controller: UiColorPickerViewController,
        color: UiColor,
        continuously: bool,
    ) {
        let _ = (view_controller, color, continuously);
        main.never()
    }

    /// `UIKit.UIColorPickerViewControllerDelegate.colorPickerViewControllerDidFinish(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "colorPickerViewControllerDidFinish(_:)")
    )]
    fn color_picker_view_controller_did_finish(
        &self,
        main: MainThread,
        view_controller: UiColorPickerViewController,
    ) {
        let _ = view_controller;
        main.never()
    }
}

/// `UIKit.UIColor.Prominence`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIColor.Prominence"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiColorProminence(pub isize);

impl UiColorProminence {
    /// `UIKit.UIColor.Prominence.primary`.
    pub const PRIMARY: UiColorProminence = UiColorProminence(0);

    /// `UIKit.UIColor.Prominence.secondary`.
    pub const SECONDARY: UiColorProminence = UiColorProminence(1);

    /// `UIKit.UIColor.Prominence.tertiary`.
    pub const TERTIARY: UiColorProminence = UiColorProminence(2);

    /// `UIKit.UIColor.Prominence.quaternary`.
    pub const QUATERNARY: UiColorProminence = UiColorProminence(3);
}

/// `UIKit.UIColorWell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIColorWell", main_actor)
)]
pub struct UiColorWell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiColorWell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiColorWell {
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

    /// The value, where `object` is a `UIKit.UIColorWell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiColorWell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiColorWell) -> bool {
        let _ = other;
        match self.absent {}
    }
}
