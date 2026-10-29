// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPasteConfiguration {
    /// `UIKit.UIPasteConfiguration.acceptableTypeIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptableTypeIdentifiers"))]
    pub fn acceptable_type_identifiers(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteConfiguration.acceptableTypeIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "acceptableTypeIdentifiers", set)
    )]
    pub fn set_acceptable_type_identifiers(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPasteConfiguration {
        main.never()
    }

    /// `UIKit.UIPasteConfiguration.init(acceptableTypeIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(acceptableTypeIdentifiers:)")
    )]
    pub fn with_acceptable_type_identifiers(
        main: MainThread,
        acceptable_type_identifiers: &[&str],
    ) -> UiPasteConfiguration {
        let _ = acceptable_type_identifiers;
        main.never()
    }

    /// `UIKit.UIPasteConfiguration.addAcceptableTypeIdentifiers(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addAcceptableTypeIdentifiers(_:)")
    )]
    pub fn add_acceptable_type_identifiers(&self, acceptable_type_identifiers: &[&str]) {
        let _ = acceptable_type_identifiers;
        match self.absent {}
    }

    /// `UIKit.UIPasteConfiguration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPasteConfiguration> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIPasteConfiguration.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIPasteConfiguration.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `any UIKit.UIPasteConfigurationSupporting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPasteConfigurationSupporting", main_actor)
)]
pub struct AnyUiPasteConfigurationSupporting {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPasteConfigurationSupporting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPasteConfigurationSupporting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPasteConfigurationSupporting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIPasteControl`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPasteControl", main_actor)
)]
pub struct UiPasteControl {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPasteControl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPasteControl {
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

    /// The value, where `object` is a `UIKit.UIPasteControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPasteControl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPasteControl) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPasteControl {
    /// `UIKit.UIPasteControl.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> UiPasteControlConfiguration {
        match self.absent {}
    }

    /// `UIKit.UIPasteControl.target`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "target"))]
    pub fn target(&self) -> Option<AnyUiPasteConfigurationSupporting> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteControl.target`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "target", set))]
    pub fn set_target(&self, value: Option<&AnyUiPasteConfigurationSupporting>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteControl.init(configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(configuration:)"))]
    pub fn with_configuration(
        main: MainThread,
        configuration: &UiPasteControlConfiguration,
    ) -> UiPasteControl {
        let _ = configuration;
        main.never()
    }

    /// `UIKit.UIPasteControl.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPasteControl> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIPasteControl.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiPasteControl {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIPasteControl.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiPasteControl {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UIPasteControl.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPasteControl {
        main.never()
    }
}
