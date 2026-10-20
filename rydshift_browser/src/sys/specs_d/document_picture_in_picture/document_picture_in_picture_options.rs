// What `document-picture-in-picture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `DocumentPictureInPictureOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct DocumentPictureInPictureOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "width"))]
    pub width: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "height"))]
    pub height: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "disallowReturnToOpener"))]
    pub disallow_return_to_opener: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "preferInitialWindowPlacement"))]
    pub prefer_initial_window_placement: Option<bool>,
}

/// The dictionary `DocumentPictureInPictureEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct DocumentPictureInPictureEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "window"))]
    pub window: Window,
}
