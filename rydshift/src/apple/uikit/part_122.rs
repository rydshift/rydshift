// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiColor {
    /// `UIKit.UIColor.systemFill`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemFill"))]
    pub fn system_fill(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.secondarySystemFill`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secondarySystemFill")
    )]
    pub fn secondary_system_fill(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.tertiarySystemFill`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tertiarySystemFill"))]
    pub fn tertiary_system_fill(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.quaternarySystemFill`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "quaternarySystemFill")
    )]
    pub fn quaternary_system_fill(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.lightText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lightText"))]
    pub fn light_text(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.darkText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "darkText"))]
    pub fn dark_text(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.accessibilityName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityName"))]
    pub fn accessibility_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIColor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIColor.readableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readableTypeIdentifiersForItemProvider")
    )]
    pub fn readable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }
}

impl UiColor {
    /// `UIKit.UIColor.object(withItemProviderData:typeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "object(withItemProviderData:typeIdentifier:)",
            throws
        )
    )]
    pub fn object(
        platform: Platform,
        data: &[u8],
        type_identifier: &str,
    ) -> Result<UiColor, Error> {
        let _ = (data, type_identifier);
        platform.never()
    }

    /// `UIKit.UIColor.writableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "writableTypeIdentifiersForItemProvider")
    )]
    pub fn writable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `UIKit.UIColor.itemProviderVisibilityForRepresentation(withTypeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "itemProviderVisibilityForRepresentation(withTypeIdentifier:)"
        )
    )]
    pub fn item_provider_visibility_for_representation(
        platform: Platform,
        type_identifier: &str,
    ) -> NsItemProviderRepresentationVisibility {
        let _ = type_identifier;
        platform.never()
    }

    /// `UIKit.UIColor.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UIColorEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIColorEffect", main_actor)
)]
pub struct UiColorEffect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiColorEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiColorEffect {
    /// The value as a `UIKit.UIVisualEffect`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_visual_effect(&self) -> UiVisualEffect {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIColorEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiColorEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiColorEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiColorEffect {
    /// `UIKit.UIColorEffect.init(color:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(color:)", available = "iOS 26.1, macCatalyst 26.1")
    )]
    pub fn with_color(
        main: MainThread,
        since: SinceIos26_1Catalyst26_1,
        color: Option<&UiColor>,
    ) -> UiColorEffect {
        let _ = (since, color);
        main.never()
    }

    /// `UIKit.UIColorEffect.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiColorEffect> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIColorEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiColorEffect {
        main.never()
    }
}
