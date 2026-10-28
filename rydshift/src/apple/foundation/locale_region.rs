// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Locale.Region`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Locale.Region"))]
pub struct LocaleRegion {
    pub(crate) absent: Absent,
}

impl Clone for LocaleRegion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocaleRegion {
    /// `Foundation.Locale.Region.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocaleRegion {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Locale.Region.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.Region.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Region.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Region.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, identifier: &str) -> LocaleRegion {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Region.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.Region.afghanistan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "afghanistan"))]
    pub fn afghanistan(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.ålandIslands`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ålandIslands"))]
    pub fn land_islands(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.albania`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "albania"))]
    pub fn albania(platform: Platform) -> LocaleRegion {
        platform.never()
    }
}

impl LocaleRegion {
    /// `Foundation.Locale.Region.algeria`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "algeria"))]
    pub fn algeria(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.americanSamoa`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "americanSamoa"))]
    pub fn american_samoa(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.andorra`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "andorra"))]
    pub fn andorra(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.angola`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "angola"))]
    pub fn angola(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.anguilla`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "anguilla"))]
    pub fn anguilla(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.antarctica`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "antarctica"))]
    pub fn antarctica(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.antiguaBarbuda`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "antiguaBarbuda"))]
    pub fn antigua_barbuda(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.argentina`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "argentina"))]
    pub fn argentina(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.armenia`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "armenia"))]
    pub fn armenia(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.aruba`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "aruba"))]
    pub fn aruba(platform: Platform) -> LocaleRegion {
        platform.never()
    }
}

impl LocaleRegion {
    /// `Foundation.Locale.Region.ascensionIsland`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ascensionIsland"))]
    pub fn ascension_island(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.australia`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "australia"))]
    pub fn australia(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.austria`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "austria"))]
    pub fn austria(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.azerbaijan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "azerbaijan"))]
    pub fn azerbaijan(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.bahamas`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bahamas"))]
    pub fn bahamas(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.bahrain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bahrain"))]
    pub fn bahrain(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.bangladesh`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bangladesh"))]
    pub fn bangladesh(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.barbados`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "barbados"))]
    pub fn barbados(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.belarus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "belarus"))]
    pub fn belarus(platform: Platform) -> LocaleRegion {
        platform.never()
    }

    /// `Foundation.Locale.Region.belgium`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "belgium"))]
    pub fn belgium(platform: Platform) -> LocaleRegion {
        platform.never()
    }
}
