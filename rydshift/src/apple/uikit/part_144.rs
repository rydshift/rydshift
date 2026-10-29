// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiColorPickerViewController {
    /// `UIKit.UIColorPickerViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiColorPickerViewControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIColorPickerViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiColorPickerViewControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIColorPickerViewController.selectedColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedColor"))]
    pub fn selected_color(&self) -> UiColor {
        match self.absent {}
    }

    /// Sets `UIKit.UIColorPickerViewController.selectedColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedColor", set))]
    pub fn set_selected_color(&self, value: &UiColor) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIColorPickerViewController.supportsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsAlpha"))]
    pub fn supports_alpha(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIColorPickerViewController.supportsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsAlpha", set))]
    pub fn set_supports_alpha(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIColorPickerViewController.supportsEyedropper`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "supportsEyedropper",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn supports_eyedropper(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIColorPickerViewController.supportsEyedropper`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "supportsEyedropper",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_supports_eyedropper(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIColorPickerViewController.maximumLinearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "maximumLinearExposure",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn maximum_linear_exposure(&self, since: SinceIos26_0Catalyst26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIColorPickerViewController.maximumLinearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "maximumLinearExposure",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_maximum_linear_exposure(&self, since: SinceIos26_0Catalyst26_0, value: f64) {
        let _ = (since, value);
        match self.absent {}
    }
}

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
    optional_requirement!("colorPickerViewController(_:didSelect:continuously:)" fn color_picker_view_controller(&self, main: MainThread, view_controller: UiColorPickerViewController, color: UiColor, continuously: bool));
    optional_requirement!("colorPickerViewControllerDidFinish(_:)" fn color_picker_view_controller_did_finish(&self, main: MainThread, view_controller: UiColorPickerViewController));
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
