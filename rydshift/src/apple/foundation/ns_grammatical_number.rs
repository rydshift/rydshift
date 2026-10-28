// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSGrammaticalNumber`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.NSGrammaticalNumber"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalNumber(pub isize);

impl NsGrammaticalNumber {
    /// `Foundation.NSGrammaticalNumber.notSet`.
    pub const NOT_SET: NsGrammaticalNumber = NsGrammaticalNumber(0);

    /// `Foundation.NSGrammaticalNumber.singular`.
    pub const SINGULAR: NsGrammaticalNumber = NsGrammaticalNumber(1);

    /// `Foundation.NSGrammaticalNumber.zero`.
    pub const ZERO: NsGrammaticalNumber = NsGrammaticalNumber(2);

    /// `Foundation.NSGrammaticalNumber.plural`.
    pub const PLURAL: NsGrammaticalNumber = NsGrammaticalNumber(3);

    /// `Foundation.NSGrammaticalNumber.pluralTwo`.
    pub const PLURAL_TWO: NsGrammaticalNumber = NsGrammaticalNumber(4);

    /// `Foundation.NSGrammaticalNumber.pluralFew`.
    pub const PLURAL_FEW: NsGrammaticalNumber = NsGrammaticalNumber(5);

    /// `Foundation.NSGrammaticalNumber.pluralMany`.
    pub const PLURAL_MANY: NsGrammaticalNumber = NsGrammaticalNumber(6);
}

/// `Foundation.NSGrammaticalPartOfSpeech`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSGrammaticalPartOfSpeech")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalPartOfSpeech(pub isize);

impl NsGrammaticalPartOfSpeech {
    /// `Foundation.NSGrammaticalPartOfSpeech.notSet`.
    pub const NOT_SET: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(0);

    /// `Foundation.NSGrammaticalPartOfSpeech.determiner`.
    pub const DETERMINER: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(1);

    /// `Foundation.NSGrammaticalPartOfSpeech.pronoun`.
    pub const PRONOUN: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(2);

    /// `Foundation.NSGrammaticalPartOfSpeech.letter`.
    pub const LETTER: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(3);

    /// `Foundation.NSGrammaticalPartOfSpeech.adverb`.
    pub const ADVERB: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(4);

    /// `Foundation.NSGrammaticalPartOfSpeech.particle`.
    pub const PARTICLE: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(5);

    /// `Foundation.NSGrammaticalPartOfSpeech.adjective`.
    pub const ADJECTIVE: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(6);

    /// `Foundation.NSGrammaticalPartOfSpeech.adposition`.
    pub const ADPOSITION: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(7);

    /// `Foundation.NSGrammaticalPartOfSpeech.verb`.
    pub const VERB: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(8);

    /// `Foundation.NSGrammaticalPartOfSpeech.noun`.
    pub const NOUN: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(9);

    /// `Foundation.NSGrammaticalPartOfSpeech.conjunction`.
    pub const CONJUNCTION: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(10);

    /// `Foundation.NSGrammaticalPartOfSpeech.numeral`.
    pub const NUMERAL: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(11);

    /// `Foundation.NSGrammaticalPartOfSpeech.interjection`.
    pub const INTERJECTION: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(12);

    /// `Foundation.NSGrammaticalPartOfSpeech.preposition`.
    pub const PREPOSITION: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(13);

    /// `Foundation.NSGrammaticalPartOfSpeech.abbreviation`.
    pub const ABBREVIATION: NsGrammaticalPartOfSpeech = NsGrammaticalPartOfSpeech(14);
}

/// `Foundation.NSGrammaticalPerson`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.NSGrammaticalPerson"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalPerson(pub isize);

impl NsGrammaticalPerson {
    /// `Foundation.NSGrammaticalPerson.notSet`.
    pub const NOT_SET: NsGrammaticalPerson = NsGrammaticalPerson(0);

    /// `Foundation.NSGrammaticalPerson.first`.
    pub const FIRST: NsGrammaticalPerson = NsGrammaticalPerson(1);

    /// `Foundation.NSGrammaticalPerson.second`.
    pub const SECOND: NsGrammaticalPerson = NsGrammaticalPerson(2);

    /// `Foundation.NSGrammaticalPerson.third`.
    pub const THIRD: NsGrammaticalPerson = NsGrammaticalPerson(3);
}

/// `Foundation.NSGrammaticalPronounType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSGrammaticalPronounType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalPronounType(pub isize);

impl NsGrammaticalPronounType {
    /// `Foundation.NSGrammaticalPronounType.notSet`.
    pub const NOT_SET: NsGrammaticalPronounType = NsGrammaticalPronounType(0);

    /// `Foundation.NSGrammaticalPronounType.personal`.
    pub const PERSONAL: NsGrammaticalPronounType = NsGrammaticalPronounType(1);

    /// `Foundation.NSGrammaticalPronounType.reflexive`.
    pub const REFLEXIVE: NsGrammaticalPronounType = NsGrammaticalPronounType(2);

    /// `Foundation.NSGrammaticalPronounType.possessive`.
    pub const POSSESSIVE: NsGrammaticalPronounType = NsGrammaticalPronounType(3);
}

/// `Foundation.NSHashEnumerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSHashEnumerator")
)]
pub struct NsHashEnumerator {
    pub(crate) absent: Absent,
}

impl Clone for NsHashEnumerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsHashEnumerator {
    /// `Foundation.NSHashEnumerator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsHashEnumerator {
        platform.never()
    }
}

/// `Foundation.NSHashTableCallBacks`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSHashTableCallBacks")
)]
pub struct NsHashTableCallBacks {
    pub(crate) absent: Absent,
}

impl Clone for NsHashTableCallBacks {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsHashTableCallBacks {
    /// `Foundation.NSHashTableCallBacks.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsHashTableCallBacks {
        platform.never()
    }
}

/// `Foundation.NSIndexPath`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSIndexPath"))]
pub struct NsIndexPath {
    pub(crate) absent: Absent,
}

impl Clone for NsIndexPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsIndexPath {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSIndexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsIndexPath> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsIndexPath) -> bool {
        let _ = other;
        match self.absent {}
    }
}
