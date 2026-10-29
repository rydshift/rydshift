// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIDocumentPickerViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentPickerViewController", main_actor)
)]
pub struct UiDocumentPickerViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDocumentPickerViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDocumentPickerViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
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

    /// The value, where `object` is a `UIKit.UIDocumentPickerViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentPickerViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentPickerViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDocumentPickerViewController {
    /// `UIKit.UIDocumentPickerViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiDocumentPickerViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIDocumentPickerViewController.init(forExporting:asCopy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forExporting:asCopy:)"))]
    pub fn with_for_exporting_as_copy(
        main: MainThread,
        urls: &[&Url],
        as_copy: bool,
    ) -> UiDocumentPickerViewController {
        let _ = (urls, as_copy);
        main.never()
    }

    /// `UIKit.UIDocumentPickerViewController.init(forExporting:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forExporting:)"))]
    pub fn with_for_exporting(main: MainThread, urls: &[&Url]) -> UiDocumentPickerViewController {
        let _ = urls;
        main.never()
    }

    /// `UIKit.UIDocumentPickerViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiDocumentPickerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentPickerViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiDocumentPickerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentPickerViewController.allowsMultipleSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMultipleSelection"))]
    pub fn allows_multiple_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentPickerViewController.allowsMultipleSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelection", set)
    )]
    pub fn set_allows_multiple_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentPickerViewController.shouldShowFileExtensions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldShowFileExtensions"))]
    pub fn should_show_file_extensions(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentPickerViewController.shouldShowFileExtensions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldShowFileExtensions", set)
    )]
    pub fn set_should_show_file_extensions(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentPickerViewController.directoryURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "directoryURL"))]
    pub fn directory_url(&self) -> Option<Url> {
        match self.absent {}
    }
}

impl UiDocumentPickerViewController {
    /// Sets `UIKit.UIDocumentPickerViewController.directoryURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "directoryURL", set))]
    pub fn set_directory_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentPickerViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiDocumentPickerViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIDocumentPickerViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDocumentPickerViewController {
        main.never()
    }
}

/// `UIKit.UIDocumentProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentProperties", main_actor)
)]
pub struct UiDocumentProperties {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDocumentProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDocumentProperties {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDocumentProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentProperties> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentProperties) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDocumentProperties {
    /// `UIKit.UIDocumentProperties.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(main: MainThread, url: &Url) -> UiDocumentProperties {
        let _ = url;
        main.never()
    }

    /// `UIKit.UIDocumentProperties.wantsIconRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsIconRepresentation"))]
    pub fn wants_icon_representation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentProperties.wantsIconRepresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "wantsIconRepresentation", set)
    )]
    pub fn set_wants_icon_representation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
