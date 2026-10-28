// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSGrammaticalCase`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.NSGrammaticalCase"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalCase(pub isize);

impl NsGrammaticalCase {
    /// `Foundation.NSGrammaticalCase.notSet`.
    pub const NOT_SET: NsGrammaticalCase = NsGrammaticalCase(0);

    /// `Foundation.NSGrammaticalCase.nominative`.
    pub const NOMINATIVE: NsGrammaticalCase = NsGrammaticalCase(1);

    /// `Foundation.NSGrammaticalCase.accusative`.
    pub const ACCUSATIVE: NsGrammaticalCase = NsGrammaticalCase(2);

    /// `Foundation.NSGrammaticalCase.dative`.
    pub const DATIVE: NsGrammaticalCase = NsGrammaticalCase(3);

    /// `Foundation.NSGrammaticalCase.genitive`.
    pub const GENITIVE: NsGrammaticalCase = NsGrammaticalCase(4);

    /// `Foundation.NSGrammaticalCase.prepositional`.
    pub const PREPOSITIONAL: NsGrammaticalCase = NsGrammaticalCase(5);

    /// `Foundation.NSGrammaticalCase.ablative`.
    pub const ABLATIVE: NsGrammaticalCase = NsGrammaticalCase(6);

    /// `Foundation.NSGrammaticalCase.adessive`.
    pub const ADESSIVE: NsGrammaticalCase = NsGrammaticalCase(7);

    /// `Foundation.NSGrammaticalCase.allative`.
    pub const ALLATIVE: NsGrammaticalCase = NsGrammaticalCase(8);

    /// `Foundation.NSGrammaticalCase.elative`.
    pub const ELATIVE: NsGrammaticalCase = NsGrammaticalCase(9);

    /// `Foundation.NSGrammaticalCase.illative`.
    pub const ILLATIVE: NsGrammaticalCase = NsGrammaticalCase(10);

    /// `Foundation.NSGrammaticalCase.essive`.
    pub const ESSIVE: NsGrammaticalCase = NsGrammaticalCase(11);

    /// `Foundation.NSGrammaticalCase.inessive`.
    pub const INESSIVE: NsGrammaticalCase = NsGrammaticalCase(12);

    /// `Foundation.NSGrammaticalCase.locative`.
    pub const LOCATIVE: NsGrammaticalCase = NsGrammaticalCase(13);

    /// `Foundation.NSGrammaticalCase.translative`.
    pub const TRANSLATIVE: NsGrammaticalCase = NsGrammaticalCase(14);
}

/// `Foundation.NSGrammaticalDefiniteness`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSGrammaticalDefiniteness")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalDefiniteness(pub isize);

impl NsGrammaticalDefiniteness {
    /// `Foundation.NSGrammaticalDefiniteness.notSet`.
    pub const NOT_SET: NsGrammaticalDefiniteness = NsGrammaticalDefiniteness(0);

    /// `Foundation.NSGrammaticalDefiniteness.indefinite`.
    pub const INDEFINITE: NsGrammaticalDefiniteness = NsGrammaticalDefiniteness(1);

    /// `Foundation.NSGrammaticalDefiniteness.definite`.
    pub const DEFINITE: NsGrammaticalDefiniteness = NsGrammaticalDefiniteness(2);
}

/// `Foundation.NSGrammaticalDetermination`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSGrammaticalDetermination")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalDetermination(pub isize);

impl NsGrammaticalDetermination {
    /// `Foundation.NSGrammaticalDetermination.notSet`.
    pub const NOT_SET: NsGrammaticalDetermination = NsGrammaticalDetermination(0);

    /// `Foundation.NSGrammaticalDetermination.independent`.
    pub const INDEPENDENT: NsGrammaticalDetermination = NsGrammaticalDetermination(1);

    /// `Foundation.NSGrammaticalDetermination.dependent`.
    pub const DEPENDENT: NsGrammaticalDetermination = NsGrammaticalDetermination(2);
}

/// `Foundation.NSGrammaticalGender`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.NSGrammaticalGender"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalGender(pub isize);

impl NsGrammaticalGender {
    /// `Foundation.NSGrammaticalGender.notSet`.
    pub const NOT_SET: NsGrammaticalGender = NsGrammaticalGender(0);

    /// `Foundation.NSGrammaticalGender.feminine`.
    pub const FEMININE: NsGrammaticalGender = NsGrammaticalGender(1);

    /// `Foundation.NSGrammaticalGender.masculine`.
    pub const MASCULINE: NsGrammaticalGender = NsGrammaticalGender(2);

    /// `Foundation.NSGrammaticalGender.neuter`.
    pub const NEUTER: NsGrammaticalGender = NsGrammaticalGender(3);
}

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
