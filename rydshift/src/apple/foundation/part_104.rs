// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Morphology {
    /// Sets `Foundation.Morphology.grammaticalPerson`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "grammaticalPerson", set))]
    pub fn set_grammatical_person(&mut self, value: Option<MorphologyGrammaticalPerson>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.pronounType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pronounType"))]
    pub fn pronoun_type(&self) -> Option<MorphologyPronounType> {
        match self.absent {}
    }

    /// Sets `Foundation.Morphology.pronounType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pronounType", set))]
    pub fn set_pronoun_type(&mut self, value: Option<MorphologyPronounType>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.determination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "determination"))]
    pub fn determination(&self) -> Option<MorphologyDetermination> {
        match self.absent {}
    }

    /// Sets `Foundation.Morphology.determination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "determination", set))]
    pub fn set_determination(&mut self, value: Option<MorphologyDetermination>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.definiteness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "definiteness"))]
    pub fn definiteness(&self) -> Option<MorphologyDefiniteness> {
        match self.absent {}
    }

    /// Sets `Foundation.Morphology.definiteness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "definiteness", set))]
    pub fn set_definiteness(&mut self, value: Option<MorphologyDefiniteness>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Morphology.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Morphology.isUnspecified`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUnspecified"))]
    pub fn is_unspecified(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Morphology.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "user"))]
    pub fn user(platform: Platform) -> Morphology {
        platform.never()
    }
}

/// `Foundation.Morphology.Definiteness`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Morphology.Definiteness")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MorphologyDefiniteness {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "indefinite"))]
    Indefinite,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "definite"))]
    Definite,
}

/// `Foundation.Morphology.Determination`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Morphology.Determination")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MorphologyDetermination {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "independent"))]
    Independent,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dependent"))]
    Dependent,
}

/// `Foundation.Morphology.GrammaticalCase`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Morphology.GrammaticalCase")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MorphologyGrammaticalCase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nominative"))]
    Nominative,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "accusative"))]
    Accusative,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dative"))]
    Dative,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "genitive"))]
    Genitive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "prepositional"))]
    Prepositional,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ablative"))]
    Ablative,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "adessive"))]
    Adessive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "allative"))]
    Allative,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "elative"))]
    Elative,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "illative"))]
    Illative,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "essive"))]
    Essive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inessive"))]
    Inessive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "locative"))]
    Locative,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "translative"))]
    Translative,
}

/// `Foundation.Morphology.GrammaticalGender`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Morphology.GrammaticalGender")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MorphologyGrammaticalGender {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "feminine"))]
    Feminine,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "masculine"))]
    Masculine,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "neuter"))]
    Neuter,
}

/// `Foundation.Morphology.GrammaticalNumber`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Morphology.GrammaticalNumber")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MorphologyGrammaticalNumber {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "singular"))]
    Singular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "zero"))]
    Zero,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plural"))]
    Plural,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pluralTwo"))]
    PluralTwo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pluralFew"))]
    PluralFew,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pluralMany"))]
    PluralMany,
}

/// `Foundation.Morphology.GrammaticalPerson`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Morphology.GrammaticalPerson")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MorphologyGrammaticalPerson {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "first"))]
    First,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "second"))]
    Second,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "third"))]
    Third,
}

/// `Foundation.Morphology.PartOfSpeech`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Morphology.PartOfSpeech")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MorphologyPartOfSpeech {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "determiner"))]
    Determiner,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pronoun"))]
    Pronoun,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "letter"))]
    Letter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "adverb"))]
    Adverb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "particle"))]
    Particle,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "adjective"))]
    Adjective,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "adposition"))]
    Adposition,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "verb"))]
    Verb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noun"))]
    Noun,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "conjunction"))]
    Conjunction,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "numeral"))]
    Numeral,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "interjection"))]
    Interjection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "preposition"))]
    Preposition,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "abbreviation"))]
    Abbreviation,
}

/// `Foundation.Morphology.Pronoun`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Morphology.Pronoun")
)]
pub struct MorphologyPronoun {
    pub(crate) absent: Absent,
}

impl Clone for MorphologyPronoun {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
