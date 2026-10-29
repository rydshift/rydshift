// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSPerformService(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSPerformService(_:_:)")
)]
pub fn ns_perform_service(
    platform: Platform,
    item_name: &str,
    pboard: Option<&NsPasteboard>,
) -> bool {
    let _ = (item_name, pboard);
    platform.never()
}

/// `AppKit.NSSetShowsServicesMenuItem(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSSetShowsServicesMenuItem(_:_:)")
)]
pub fn ns_set_shows_services_menu_item(
    platform: Platform,
    item_name: &str,
    enabled: bool,
) -> isize {
    let _ = (item_name, enabled);
    platform.never()
}

/// `AppKit.NSShowsServicesMenuItem(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSShowsServicesMenuItem(_:)")
)]
pub fn ns_shows_services_menu_item(platform: Platform, item_name: &str) -> bool {
    let _ = item_name;
    platform.never()
}

/// `AppKit.NSUpdateDynamicServices()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSUpdateDynamicServices()")
)]
pub fn ns_update_dynamic_services(platform: Platform) {
    platform.never()
}

/// `AppKit.NSDottedFrameRect(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSDottedFrameRect(_:)")
)]
pub fn ns_dotted_frame_rect(platform: Platform, rect: CgRect) {
    let _ = rect;
    platform.never()
}

/// `AppKit.NSDrawButton(_:_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "AppKit.NSDrawButton(_:_:)"))]
pub fn ns_draw_button(platform: Platform, rect: CgRect, clip_rect: CgRect) {
    let _ = (rect, clip_rect);
    platform.never()
}

/// `AppKit.NSDrawDarkBezel(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSDrawDarkBezel(_:_:)")
)]
pub fn ns_draw_dark_bezel(platform: Platform, rect: CgRect, clip_rect: CgRect) {
    let _ = (rect, clip_rect);
    platform.never()
}

/// `AppKit.NSDrawGrayBezel(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSDrawGrayBezel(_:_:)")
)]
pub fn ns_draw_gray_bezel(platform: Platform, rect: CgRect, clip_rect: CgRect) {
    let _ = (rect, clip_rect);
    platform.never()
}

/// `AppKit.NSDrawGroove(_:_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "AppKit.NSDrawGroove(_:_:)"))]
pub fn ns_draw_groove(platform: Platform, rect: CgRect, clip_rect: CgRect) {
    let _ = (rect, clip_rect);
    platform.never()
}

/// `AppKit.NSDrawLightBezel(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSDrawLightBezel(_:_:)")
)]
pub fn ns_draw_light_bezel(platform: Platform, rect: CgRect, clip_rect: CgRect) {
    let _ = (rect, clip_rect);
    platform.never()
}

/// `AppKit.NSDrawWhiteBezel(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSDrawWhiteBezel(_:_:)")
)]
pub fn ns_draw_white_bezel(platform: Platform, rect: CgRect, clip_rect: CgRect) {
    let _ = (rect, clip_rect);
    platform.never()
}

/// `AppKit.NSDrawWindowBackground(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSDrawWindowBackground(_:)")
)]
pub fn ns_draw_window_background(platform: Platform, rect: CgRect) {
    let _ = rect;
    platform.never()
}

/// `AppKit.NSEraseRect(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "AppKit.NSEraseRect(_:)"))]
pub fn ns_erase_rect(platform: Platform, rect: CgRect) {
    let _ = rect;
    platform.never()
}

/// `AppKit.NSIsControllerMarker(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "AppKit.NSIsControllerMarker(_:)")
)]
pub fn ns_is_controller_marker(platform: Platform, object: Option<&NsObject>) -> bool {
    let _ = object;
    platform.never()
}
