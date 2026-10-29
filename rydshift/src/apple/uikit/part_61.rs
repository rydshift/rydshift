// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiActivityIndicatorView {
    /// `UIKit.UIActivityIndicatorView.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(
        main: MainThread,
        style: UiActivityIndicatorViewStyle,
    ) -> UiActivityIndicatorView {
        let _ = style;
        main.never()
    }

    /// `UIKit.UIActivityIndicatorView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiActivityIndicatorView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIActivityIndicatorView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiActivityIndicatorView {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIActivityIndicatorView.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> UiActivityIndicatorViewStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIActivityIndicatorView.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&self, value: UiActivityIndicatorViewStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIActivityIndicatorView.hidesWhenStopped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesWhenStopped"))]
    pub fn hides_when_stopped(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIActivityIndicatorView.hidesWhenStopped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesWhenStopped", set))]
    pub fn set_hides_when_stopped(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIActivityIndicatorView.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIActivityIndicatorView.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIActivityIndicatorView.startAnimating()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startAnimating()"))]
    pub fn start_animating(&self) {
        match self.absent {}
    }
}

impl UiActivityIndicatorView {
    /// `UIKit.UIActivityIndicatorView.stopAnimating()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopAnimating()"))]
    pub fn stop_animating(&self) {
        match self.absent {}
    }

    /// `UIKit.UIActivityIndicatorView.isAnimating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAnimating"))]
    pub fn is_animating(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIActivityIndicatorView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiActivityIndicatorView {
        main.never()
    }
}

/// `UIKit.UIActivityIndicatorView.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIActivityIndicatorView.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiActivityIndicatorViewStyle(pub isize);

impl UiActivityIndicatorViewStyle {
    /// `UIKit.UIActivityIndicatorView.Style.medium`.
    pub const MEDIUM: UiActivityIndicatorViewStyle = UiActivityIndicatorViewStyle(100);

    /// `UIKit.UIActivityIndicatorView.Style.large`.
    pub const LARGE: UiActivityIndicatorViewStyle = UiActivityIndicatorViewStyle(101);
}

/// `UIKit.UIActivityItemProvider`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIActivityItemProvider"))]
pub struct UiActivityItemProvider {
    pub(crate) absent: Absent,
}

impl Clone for UiActivityItemProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiActivityItemProvider {
    /// The value as a `Foundation.Operation`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_operation(&self) -> Operation {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIActivityItemProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiActivityItemProvider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiActivityItemProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiActivityItemProvider {
    /// `UIKit.UIActivityItemProvider.init(placeholderItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(placeholderItem:)"))]
    pub fn with_placeholder_item(
        platform: Platform,
        placeholder_item: &NsObject,
    ) -> UiActivityItemProvider {
        let _ = placeholder_item;
        platform.never()
    }

    /// `UIKit.UIActivityItemProvider.activityType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activityType"))]
    pub fn activity_type(&self) -> Option<UiActivityActivityType> {
        match self.absent {}
    }

    /// `UIKit.UIActivityItemProvider.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiActivityItemProvider {
        platform.never()
    }

    /// `UIKit.UIActivityItemProvider.activityViewController(_:subjectForActivityType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "activityViewController(_:subjectForActivityType:)")
    )]
    pub fn activity_view_controller_subject_for_activity_type(
        &self,
        activity_view_controller: &UiActivityViewController,
        activity_type: Option<&UiActivityActivityType>,
    ) -> String {
        let _ = (activity_view_controller, activity_type);
        match self.absent {}
    }

    /// `UIKit.UIActivityItemProvider.activityViewController(_:dataTypeIdentifierForActivityType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "activityViewController(_:dataTypeIdentifierForActivityType:)"
        )
    )]
    pub fn activity_view_controller_data_type_identifier_for_activity_type(
        &self,
        activity_view_controller: &UiActivityViewController,
        activity_type: Option<&UiActivityActivityType>,
    ) -> String {
        let _ = (activity_view_controller, activity_type);
        match self.absent {}
    }

    /// `UIKit.UIActivityItemProvider.activityViewController(_:thumbnailImageForActivityType:suggestedSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "activityViewController(_:thumbnailImageForActivityType:suggestedSize:)"
        )
    )]
    pub fn activity_view_controller_thumbnail_image_for_activity_type_suggested_size(
        &self,
        activity_view_controller: &UiActivityViewController,
        activity_type: Option<&UiActivityActivityType>,
        size: CgSize,
    ) -> Option<UiImage> {
        let _ = (activity_view_controller, activity_type, size);
        match self.absent {}
    }
}
