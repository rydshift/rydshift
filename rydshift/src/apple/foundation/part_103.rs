// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl MeasurementFormatter {
    /// `Foundation.MeasurementFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> MeasurementFormatter {
        platform.never()
    }

    /// `Foundation.MeasurementFormatter.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.MeasurementFormatter.UnitOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.MeasurementFormatter.UnitOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MeasurementFormatterUnitOptions(pub usize);

impl std::ops::BitOr for MeasurementFormatterUnitOptions {
    type Output = MeasurementFormatterUnitOptions;

    fn bitor(self, other: MeasurementFormatterUnitOptions) -> MeasurementFormatterUnitOptions {
        MeasurementFormatterUnitOptions(self.0 | other.0)
    }
}

impl MeasurementFormatterUnitOptions {
    /// `Foundation.MeasurementFormatter.UnitOptions.providedUnit`.
    pub const PROVIDED_UNIT: MeasurementFormatterUnitOptions = MeasurementFormatterUnitOptions(1);

    /// `Foundation.MeasurementFormatter.UnitOptions.naturalScale`.
    pub const NATURAL_SCALE: MeasurementFormatterUnitOptions = MeasurementFormatterUnitOptions(2);

    /// `Foundation.MeasurementFormatter.UnitOptions.temperatureWithoutUnit`.
    pub const TEMPERATURE_WITHOUT_UNIT: MeasurementFormatterUnitOptions =
        MeasurementFormatterUnitOptions(4);
}

/// `Foundation.MessagePort`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.MessagePort"))]
pub struct MessagePort {
    pub(crate) absent: Absent,
}

impl Clone for MessagePort {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MessagePort {
    /// The value as a `Foundation.Port`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_port(&self) -> Port {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.MessagePort`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<MessagePort> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &MessagePort) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl MessagePort {
    /// `Foundation.MessagePort.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<MessagePort> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.MessagePort.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> MessagePort {
        platform.never()
    }
}

/// `Foundation.Morphology`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Morphology"))]
pub struct Morphology {
    pub(crate) absent: Absent,
}

impl Clone for Morphology {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Morphology {
    /// `Foundation.Morphology.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Morphology {
        platform.never()
    }

    /// `Foundation.Morphology.grammaticalGender`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "grammaticalGender"))]
    pub fn grammatical_gender(&self) -> Option<MorphologyGrammaticalGender> {
        match self.absent {}
    }

    /// Sets `Foundation.Morphology.grammaticalGender`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "grammaticalGender", set))]
    pub fn set_grammatical_gender(&mut self, value: Option<MorphologyGrammaticalGender>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.partOfSpeech`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "partOfSpeech"))]
    pub fn part_of_speech(&self) -> Option<MorphologyPartOfSpeech> {
        match self.absent {}
    }

    /// Sets `Foundation.Morphology.partOfSpeech`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "partOfSpeech", set))]
    pub fn set_part_of_speech(&mut self, value: Option<MorphologyPartOfSpeech>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.number`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "number"))]
    pub fn number(&self) -> Option<MorphologyGrammaticalNumber> {
        match self.absent {}
    }

    /// Sets `Foundation.Morphology.number`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "number", set))]
    pub fn set_number(&mut self, value: Option<MorphologyGrammaticalNumber>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.grammaticalCase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "grammaticalCase"))]
    pub fn grammatical_case(&self) -> Option<MorphologyGrammaticalCase> {
        match self.absent {}
    }

    /// Sets `Foundation.Morphology.grammaticalCase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "grammaticalCase", set))]
    pub fn set_grammatical_case(&mut self, value: Option<MorphologyGrammaticalCase>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.grammaticalPerson`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "grammaticalPerson"))]
    pub fn grammatical_person(&self) -> Option<MorphologyGrammaticalPerson> {
        match self.absent {}
    }
}
