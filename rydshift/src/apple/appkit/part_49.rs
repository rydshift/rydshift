// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBitmapImageRep {
    /// `AppKit.NSBitmapImageRep.init(cgImage:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgImage:)"))]
    pub fn with_cg_image(platform: Platform, cg_image: &CgImage) -> NsBitmapImageRep {
        let _ = cg_image;
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.imageReps(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "imageReps(with:)"))]
    pub fn image_reps(platform: Platform, data: &[u8]) -> Vec<NsImageRep> {
        let _ = data;
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> Option<NsBitmapImageRep> {
        let _ = data;
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.isPlanar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPlanar"))]
    pub fn is_planar(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.samplesPerPixel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "samplesPerPixel"))]
    pub fn samples_per_pixel(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.bitsPerPixel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitsPerPixel"))]
    pub fn bits_per_pixel(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.bytesPerRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bytesPerRow"))]
    pub fn bytes_per_row(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.bytesPerPlane`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bytesPerPlane"))]
    pub fn bytes_per_plane(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.numberOfPlanes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfPlanes"))]
    pub fn number_of_planes(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.bitmapFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitmapFormat"))]
    pub fn bitmap_format(&self) -> NsBitmapImageRepFormat {
        match self.absent {}
    }
}

impl NsBitmapImageRep {
    /// `AppKit.NSBitmapImageRep.setCompression(_:factor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setCompression(_:factor:)"))]
    pub fn set_compression(&self, compression: NsBitmapImageRepTiffCompression, factor: f32) {
        let _ = (compression, factor);
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.tiffRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tiffRepresentation"))]
    pub fn tiff_representation(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.tiffRepresentation(using:factor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tiffRepresentation(using:factor:)")
    )]
    pub fn tiff_representation_using_factor(
        &self,
        comp: NsBitmapImageRepTiffCompression,
        factor: f32,
    ) -> Option<Vec<u8>> {
        let _ = (comp, factor);
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.tiffRepresentationOfImageReps(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "tiffRepresentationOfImageReps(in:)")
    )]
    pub fn tiff_representation_of_image_reps_in(
        platform: Platform,
        array: &[&NsImageRep],
    ) -> Option<Vec<u8>> {
        let _ = array;
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.tiffRepresentationOfImageReps(in:using:factor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "tiffRepresentationOfImageReps(in:using:factor:)")
    )]
    pub fn tiff_representation_of_image_reps_in_using_factor(
        platform: Platform,
        array: &[&NsImageRep],
        comp: NsBitmapImageRepTiffCompression,
        factor: f32,
    ) -> Option<Vec<u8>> {
        let _ = (array, comp, factor);
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.localizedName(forTIFFCompressionType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localizedName(forTIFFCompressionType:)")
    )]
    pub fn localized_name(
        platform: Platform,
        compression: NsBitmapImageRepTiffCompression,
    ) -> Option<String> {
        let _ = compression;
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.canBeCompressed(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canBeCompressed(using:)"))]
    pub fn can_be_compressed(&self, compression: NsBitmapImageRepTiffCompression) -> bool {
        let _ = compression;
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.colorize(byMappingGray:to:blackMapping:whiteMapping:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "colorize(byMappingGray:to:blackMapping:whiteMapping:)")
    )]
    pub fn colorize(
        &self,
        mid_point: f64,
        mid_point_color: Option<&NsColor>,
        shadow_color: Option<&NsColor>,
        light_color: Option<&NsColor>,
    ) {
        let _ = (mid_point, mid_point_color, shadow_color, light_color);
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.incrementalLoad(from:complete:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "incrementalLoad(from:complete:)")
    )]
    pub fn incremental_load(&self, data: &[u8], complete: bool) -> isize {
        let _ = (data, complete);
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.setColor(_:atX:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setColor(_:atX:y:)"))]
    pub fn set_color(&self, color: &NsColor, x: isize, y: isize) {
        let _ = (color, x, y);
        match self.absent {}
    }
}
