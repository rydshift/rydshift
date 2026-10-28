// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImage {
    /// `AppKit.NSImage.touchBarSlideshowTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarSlideshowTemplateName")
    )]
    pub fn touch_bar_slideshow_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTagIconTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTagIconTemplateName")
    )]
    pub fn touch_bar_tag_icon_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTextBoldTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextBoldTemplateName")
    )]
    pub fn touch_bar_text_bold_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTextBoxTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextBoxTemplateName")
    )]
    pub fn touch_bar_text_box_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTextCenterAlignTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextCenterAlignTemplateName")
    )]
    pub fn touch_bar_text_center_align_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTextItalicTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextItalicTemplateName")
    )]
    pub fn touch_bar_text_italic_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTextJustifiedAlignTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextJustifiedAlignTemplateName")
    )]
    pub fn touch_bar_text_justified_align_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTextLeftAlignTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextLeftAlignTemplateName")
    )]
    pub fn touch_bar_text_left_align_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTextListTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextListTemplateName")
    )]
    pub fn touch_bar_text_list_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTextRightAlignTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextRightAlignTemplateName")
    )]
    pub fn touch_bar_text_right_align_template_name(platform: Platform) -> String {
        platform.never()
    }
}

impl NsImage {
    /// `AppKit.NSImage.touchBarTextStrikethroughTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextStrikethroughTemplateName")
    )]
    pub fn touch_bar_text_strikethrough_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTextUnderlineTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextUnderlineTemplateName")
    )]
    pub fn touch_bar_text_underline_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarUserAddTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarUserAddTemplateName")
    )]
    pub fn touch_bar_user_add_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarUserGroupTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarUserGroupTemplateName")
    )]
    pub fn touch_bar_user_group_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarUserTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarUserTemplateName")
    )]
    pub fn touch_bar_user_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarVolumeDownTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarVolumeDownTemplateName")
    )]
    pub fn touch_bar_volume_down_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarVolumeUpTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarVolumeUpTemplateName")
    )]
    pub fn touch_bar_volume_up_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarPlayheadTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarPlayheadTemplateName")
    )]
    pub fn touch_bar_playhead_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsImage {
        platform.never()
    }
}

/// `AppKit.NSImageAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSImageAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignCenter"))]
    AlignCenter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignTop"))]
    AlignTop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignTopLeft"))]
    AlignTopLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignTopRight"))]
    AlignTopRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignLeft"))]
    AlignLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignBottom"))]
    AlignBottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignBottomLeft"))]
    AlignBottomLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignBottomRight"))]
    AlignBottomRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignRight"))]
    AlignRight,
}

/// `AppKit.NSImage.CacheMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSImage.CacheMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageCacheMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "always"))]
    Always,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bySize"))]
    BySize,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "never"))]
    Never,
}
