// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontManager {
    /// `AppKit.NSFontManager.availableFonts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableFonts"))]
    pub fn available_fonts(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSFontManager.availableFontFamilies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableFontFamilies"))]
    pub fn available_font_families(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSFontManager.convert(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:)"))]
    pub fn convert(&self, font_obj: &NsFont) -> NsFont {
        let _ = font_obj;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.convert(_:toSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:toSize:)"))]
    pub fn convert_to_size(&self, font_obj: &NsFont, size: f64) -> NsFont {
        let _ = (font_obj, size);
        match self.absent {}
    }

    /// `AppKit.NSFontManager.convert(_:toFace:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:toFace:)"))]
    pub fn convert_to_face(&self, font_obj: &NsFont, typeface: &str) -> Option<NsFont> {
        let _ = (font_obj, typeface);
        match self.absent {}
    }

    /// `AppKit.NSFontManager.convert(_:toFamily:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:toFamily:)"))]
    pub fn convert_to_family(&self, font_obj: &NsFont, family: &str) -> NsFont {
        let _ = (font_obj, family);
        match self.absent {}
    }

    /// `AppKit.NSFontManager.convert(_:toHaveTrait:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:toHaveTrait:)"))]
    pub fn convert_to_have_trait(&self, font_obj: &NsFont, trait_: &NsFontTraitMask) -> NsFont {
        let _ = (font_obj, trait_);
        match self.absent {}
    }

    /// `AppKit.NSFontManager.convert(_:toNotHaveTrait:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:toNotHaveTrait:)"))]
    pub fn convert_to_not_have_trait(&self, font_obj: &NsFont, trait_: &NsFontTraitMask) -> NsFont {
        let _ = (font_obj, trait_);
        match self.absent {}
    }

    /// `AppKit.NSFontManager.convertWeight(_:of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertWeight(_:of:)"))]
    pub fn convert_weight(&self, up_flag: bool, font_obj: &NsFont) -> NsFont {
        let _ = (up_flag, font_obj);
        match self.absent {}
    }

    /// `AppKit.NSFontManager.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }
}

impl NsFontManager {
    /// Sets `AppKit.NSFontManager.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.sendAction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendAction()"))]
    pub fn send_action(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSFontManager.localizedName(forFamily:face:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedName(forFamily:face:)")
    )]
    pub fn localized_name(&self, family: &str, face_key: Option<&str>) -> String {
        let _ = (family, face_key);
        match self.absent {}
    }

    /// `AppKit.NSFontManager.currentFontAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentFontAction"))]
    pub fn current_font_action(&self) -> NsFontAction {
        match self.absent {}
    }

    /// `AppKit.NSFontManager.convertFontTraits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFontTraits(_:)"))]
    pub fn convert_font_traits(&self, traits: &NsFontTraitMask) -> NsFontTraitMask {
        let _ = traits;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.fontNamed(_:hasTraits:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontNamed(_:hasTraits:)"))]
    pub fn font_named(&self, f_name: &str, some_traits: &NsFontTraitMask) -> bool {
        let _ = (f_name, some_traits);
        match self.absent {}
    }

    /// `AppKit.NSFontManager.availableFontNames(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "availableFontNames(with:)"))]
    pub fn available_font_names(&self, some_traits: &NsFontTraitMask) -> Option<Vec<String>> {
        let _ = some_traits;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.addFontTrait(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addFontTrait(_:)"))]
    pub fn add_font_trait(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.removeFontTrait(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeFontTrait(_:)"))]
    pub fn remove_font_trait(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.modifyFontViaPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "modifyFontViaPanel(_:)"))]
    pub fn modify_font_via_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsFontManager {
    /// `AppKit.NSFontManager.modifyFont(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "modifyFont(_:)"))]
    pub fn modify_font(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.orderFrontFontPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFrontFontPanel(_:)"))]
    pub fn order_front_font_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.orderFrontStylesPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFrontStylesPanel(_:)"))]
    pub fn order_front_styles_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFontManager {
        platform.never()
    }

    /// `AppKit.NSFontManager.validateMenuItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateMenuItem(_:)", main_actor)
    )]
    pub fn validate_menu_item(&self, main: MainThread, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        main.never()
    }
}
