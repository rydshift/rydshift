// What `document-picture-in-picture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `DocumentPictureInPictureOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct DocumentPictureInPictureOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "width"))]
    pub width: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "height"))]
    pub height: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "disallowReturnToOpener"))]
    pub disallow_return_to_opener: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "preferInitialWindowPlacement"))]
    pub prefer_initial_window_placement: Option<bool>,
}

/// The dictionary `DocumentPictureInPictureEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct DocumentPictureInPictureEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "window"))]
    pub window: Window,
}
