// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIHoverStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIHoverStyle", main_actor)
)]
pub struct UiHoverStyle {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiHoverStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiHoverStyle {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIHoverStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiHoverStyle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiHoverStyle) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiHoverStyle {
    /// `UIKit.UIHoverStyle.shape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shape"))]
    pub fn shape(&self) -> Option<UiShape> {
        match self.absent {}
    }

    /// Sets `UIKit.UIHoverStyle.shape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shape", set))]
    pub fn set_shape(&self, value: Option<&UiShape>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIHoverStyle.init(shape:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(shape:)"))]
    pub fn with_shape(main: MainThread, shape: Option<&UiShape>) -> UiHoverStyle {
        let _ = shape;
        main.never()
    }

    /// `UIKit.UIHoverStyle.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIHoverStyle.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIHoverStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiHoverStyle {
        main.never()
    }
}

/// `UIKit.UIImage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIImage"))]
pub struct UiImage {
    pub(crate) absent: Absent,
}

impl Clone for UiImage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiImage {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiImage> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiImage) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiImage {
    /// `UIKit.UIImage.init(imageLiteralResourceName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(imageLiteralResourceName:)")
    )]
    pub fn with_image_literal_resource_name(platform: Platform, name: &str) -> UiImage {
        let _ = name;
        platform.never()
    }

    /// `UIKit.UIImage.init(systemName:variableValue:configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(systemName:variableValue:configuration:)")
    )]
    pub fn with_system_name_variable_value_configuration(
        platform: Platform,
        name: &str,
        variable_value: f64,
        configuration: Option<&UiImageConfiguration>,
    ) -> Option<UiImage> {
        let _ = (name, variable_value, configuration);
        platform.never()
    }

    /// `UIKit.UIImage.init(named:in:variableValue:configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(named:in:variableValue:configuration:)")
    )]
    pub fn with_named_in_variable_value_configuration(
        platform: Platform,
        name: &str,
        bundle: Option<&Bundle>,
        variable_value: f64,
        configuration: Option<&UiImageConfiguration>,
    ) -> Option<UiImage> {
        let _ = (name, bundle, variable_value, configuration);
        platform.never()
    }

    /// `UIKit.UIImage.init(systemName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(systemName:)"))]
    pub fn with_system_name(platform: Platform, name: &str) -> Option<UiImage> {
        let _ = name;
        platform.never()
    }

    /// `UIKit.UIImage.init(systemName:withConfiguration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(systemName:withConfiguration:)")
    )]
    pub fn with_system_name_with_configuration(
        platform: Platform,
        name: &str,
        configuration: Option<&UiImageConfiguration>,
    ) -> Option<UiImage> {
        let _ = (name, configuration);
        platform.never()
    }

    /// `UIKit.UIImage.init(systemName:compatibleWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(systemName:compatibleWith:)")
    )]
    pub fn with_system_name_compatible_with(
        platform: Platform,
        name: &str,
        trait_collection: Option<&UiTraitCollection>,
    ) -> Option<UiImage> {
        let _ = (name, trait_collection);
        platform.never()
    }

    /// `UIKit.UIImage.init(named:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(named:)"))]
    pub fn with_named(platform: Platform, name: &str) -> Option<UiImage> {
        let _ = name;
        platform.never()
    }

    /// `UIKit.UIImage.init(named:in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(named:in:with:)"))]
    pub fn with_named_in_with(
        platform: Platform,
        name: &str,
        bundle: Option<&Bundle>,
        configuration: Option<&UiImageConfiguration>,
    ) -> Option<UiImage> {
        let _ = (name, bundle, configuration);
        platform.never()
    }

    /// `UIKit.UIImage.init(named:in:compatibleWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(named:in:compatibleWith:)")
    )]
    pub fn with_named_in_compatible_with(
        platform: Platform,
        name: &str,
        bundle: Option<&Bundle>,
        trait_collection: Option<&UiTraitCollection>,
    ) -> Option<UiImage> {
        let _ = (name, bundle, trait_collection);
        platform.never()
    }

    /// `UIKit.UIImage.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(platform: Platform, path: &str) -> Option<UiImage> {
        let _ = path;
        platform.never()
    }
}
