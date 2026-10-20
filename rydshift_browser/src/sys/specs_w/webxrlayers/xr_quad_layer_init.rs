// What `webxrlayers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `XRQuadLayerInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrQuadLayerInit {
    #[cfg_attr(rydshift, rydshift::host(member = "space"))]
    pub space: XrSpace,
    #[cfg_attr(rydshift, rydshift::host(member = "textureType"))]
    pub texture_type: Option<XrTextureType>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorFormat"))]
    pub color_format: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthFormat"))]
    pub depth_format: Option<Option<u32>>,
    #[cfg_attr(rydshift, rydshift::host(member = "mipLevels"))]
    pub mip_levels: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "viewPixelWidth"))]
    pub view_pixel_width: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "viewPixelHeight"))]
    pub view_pixel_height: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "layout"))]
    pub layout: Option<XrLayerLayout>,
    #[cfg_attr(rydshift, rydshift::host(member = "isStatic"))]
    pub is_static: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "clearOnAccess"))]
    pub clear_on_access: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "transform"))]
    pub transform: Option<Option<XrRigidTransform>>,
    #[cfg_attr(rydshift, rydshift::host(member = "width"))]
    pub width: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "height"))]
    pub height: Option<f32>,
}

/// The dictionary `XRCylinderLayerInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrCylinderLayerInit {
    #[cfg_attr(rydshift, rydshift::host(member = "space"))]
    pub space: XrSpace,
    #[cfg_attr(rydshift, rydshift::host(member = "textureType"))]
    pub texture_type: Option<XrTextureType>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorFormat"))]
    pub color_format: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthFormat"))]
    pub depth_format: Option<Option<u32>>,
    #[cfg_attr(rydshift, rydshift::host(member = "mipLevels"))]
    pub mip_levels: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "viewPixelWidth"))]
    pub view_pixel_width: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "viewPixelHeight"))]
    pub view_pixel_height: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "layout"))]
    pub layout: Option<XrLayerLayout>,
    #[cfg_attr(rydshift, rydshift::host(member = "isStatic"))]
    pub is_static: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "clearOnAccess"))]
    pub clear_on_access: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "transform"))]
    pub transform: Option<Option<XrRigidTransform>>,
    #[cfg_attr(rydshift, rydshift::host(member = "radius"))]
    pub radius: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "centralAngle"))]
    pub central_angle: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "aspectRatio"))]
    pub aspect_ratio: Option<f32>,
}

/// The dictionary `XREquirectLayerInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrEquirectLayerInit {
    #[cfg_attr(rydshift, rydshift::host(member = "space"))]
    pub space: XrSpace,
    #[cfg_attr(rydshift, rydshift::host(member = "textureType"))]
    pub texture_type: Option<XrTextureType>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorFormat"))]
    pub color_format: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthFormat"))]
    pub depth_format: Option<Option<u32>>,
    #[cfg_attr(rydshift, rydshift::host(member = "mipLevels"))]
    pub mip_levels: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "viewPixelWidth"))]
    pub view_pixel_width: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "viewPixelHeight"))]
    pub view_pixel_height: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "layout"))]
    pub layout: Option<XrLayerLayout>,
    #[cfg_attr(rydshift, rydshift::host(member = "isStatic"))]
    pub is_static: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "clearOnAccess"))]
    pub clear_on_access: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "transform"))]
    pub transform: Option<Option<XrRigidTransform>>,
    #[cfg_attr(rydshift, rydshift::host(member = "radius"))]
    pub radius: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "centralHorizontalAngle"))]
    pub central_horizontal_angle: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "upperVerticalAngle"))]
    pub upper_vertical_angle: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "lowerVerticalAngle"))]
    pub lower_vertical_angle: Option<f32>,
}

/// The dictionary `XRCubeLayerInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrCubeLayerInit {
    #[cfg_attr(rydshift, rydshift::host(member = "space"))]
    pub space: XrSpace,
    #[cfg_attr(rydshift, rydshift::host(member = "textureType"))]
    pub texture_type: Option<XrTextureType>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorFormat"))]
    pub color_format: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthFormat"))]
    pub depth_format: Option<Option<u32>>,
    #[cfg_attr(rydshift, rydshift::host(member = "mipLevels"))]
    pub mip_levels: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "viewPixelWidth"))]
    pub view_pixel_width: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "viewPixelHeight"))]
    pub view_pixel_height: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "layout"))]
    pub layout: Option<XrLayerLayout>,
    #[cfg_attr(rydshift, rydshift::host(member = "isStatic"))]
    pub is_static: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "clearOnAccess"))]
    pub clear_on_access: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "orientation"))]
    pub orientation: Option<Option<DomPointReadOnly>>,
}

/// The dictionary `XRLayerEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrLayerEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "layer"))]
    pub layer: XrLayer,
}

/// The enumeration `XRTextureType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrTextureType {
    #[cfg_attr(rydshift, rydshift::host(value = "texture"))]
    Texture,
    #[cfg_attr(rydshift, rydshift::host(value = "texture-array"))]
    TextureArray,
}
