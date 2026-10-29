// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFontPickerViewController {
    /// `UIKit.UIFontPickerViewController.init(configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(configuration:)"))]
    pub fn with_configuration(
        main: MainThread,
        configuration: &UiFontPickerViewControllerConfiguration,
    ) -> UiFontPickerViewController {
        let _ = configuration;
        main.never()
    }

    /// `UIKit.UIFontPickerViewController.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> UiFontPickerViewControllerConfiguration {
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiFontPickerViewControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFontPickerViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiFontPickerViewControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.selectedFontDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedFontDescriptor"))]
    pub fn selected_font_descriptor(&self) -> Option<UiFontDescriptor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFontPickerViewController.selectedFontDescriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedFontDescriptor", set)
    )]
    pub fn set_selected_font_descriptor(&self, value: Option<&UiFontDescriptor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiFontPickerViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIFontPickerViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiFontPickerViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIFontPickerViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFontPickerViewController {
        main.never()
    }
}

/// `UIKit.UIFontPickerViewController.Configuration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFontPickerViewController.Configuration", main_actor)
)]
pub struct UiFontPickerViewControllerConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFontPickerViewControllerConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFontPickerViewControllerConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFontPickerViewController.Configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFontPickerViewControllerConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFontPickerViewControllerConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFontPickerViewControllerConfiguration {
    /// `UIKit.UIFontPickerViewController.Configuration.includeFaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includeFaces"))]
    pub fn include_faces(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIFontPickerViewController.Configuration.includeFaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includeFaces", set))]
    pub fn set_include_faces(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.Configuration.displayUsingSystemFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayUsingSystemFont"))]
    pub fn display_using_system_font(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIFontPickerViewController.Configuration.displayUsingSystemFont`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "displayUsingSystemFont", set)
    )]
    pub fn set_display_using_system_font(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.Configuration.filteredTraits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filteredTraits"))]
    pub fn filtered_traits(&self) -> UiFontDescriptorSymbolicTraits {
        match self.absent {}
    }

    /// Sets `UIKit.UIFontPickerViewController.Configuration.filteredTraits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filteredTraits", set))]
    pub fn set_filtered_traits(&self, value: UiFontDescriptorSymbolicTraits) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.Configuration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFontPickerViewControllerConfiguration {
        main.never()
    }
}

/// `any UIKit.UIFontPickerViewControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFontPickerViewControllerDelegate", main_actor)
)]
pub struct AnyUiFontPickerViewControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFontPickerViewControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFontPickerViewControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFontPickerViewControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiFontPickerViewControllerDelegate {
    /// An object that conforms to `UIKit.UIFontPickerViewControllerDelegate` by `value`'s impl of `UiFontPickerViewControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiFontPickerViewControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiFontPickerViewControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIFontPickerViewControllerDelegate`, which a type conforms to through an adapter: `AnyUiFontPickerViewControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIFontPickerViewControllerDelegate")
)]
pub trait UiFontPickerViewControllerDelegate: Sized + 'static {
    optional_requirement!("fontPickerViewControllerDidCancel(_:)" fn font_picker_view_controller_did_cancel(&self, main: MainThread, view_controller: UiFontPickerViewController));
    optional_requirement!("fontPickerViewControllerDidPickFont(_:)" fn font_picker_view_controller_did_pick_font(&self, main: MainThread, view_controller: UiFontPickerViewController));
}
