// Host attributes that say nothing the compiler can mean: each is an error at the attribute,
// whether anything reads its item or not.

pub enum Absent {}

#[cfg_attr(rydshift, rydshift::host)]
//~^ ERROR rydshift: a host attribute is a list: `rydshift::host(..)`
pub struct Bare;

#[cfg_attr(rydshift, rydshift::host(value))]
#[cfg_attr(rydshift, rydshift::host(value))]
//~^ ERROR rydshift: an item has one host attribute
pub struct Twice;

#[cfg_attr(rydshift, rydshift::host(value))]
//~^ ERROR rydshift: a host attribute is on a struct, an enum, a field, a variant, a trait or a function
pub const LIMIT: u8 = 1;

#[cfg_attr(rydshift, rydshift::host("text"))]
//~^ ERROR rydshift: a host attribute holds words and `key = "text"`
pub struct Literal;

#[cfg_attr(rydshift, rydshift::host(dictionary(member = "mode")))]
//~^ ERROR rydshift: a host attribute holds words and `key = "text"`
pub struct Listed;

#[cfg_attr(rydshift, rydshift::host(value, dictionary))]
//~^ ERROR rydshift: this host attribute holds one entry
pub struct Both;

#[cfg_attr(rydshift, rydshift::host(shape = "round"))]
//~^ ERROR rydshift: `shape` is not a host attribute of a struct
pub struct Shaped;

#[cfg_attr(rydshift, rydshift::host(interface = "Thing"))]
pub struct Thing {
    absent: Absent,
}

impl Thing {
    #[cfg_attr(rydshift, rydshift::host(method = "a", getter = "b"))]
    //~^ ERROR rydshift: a host binding has one operation
    pub fn two(&self) -> u32 {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift::host(throws))]
    //~^ ERROR rydshift: a host binding names its operation
    pub fn nameless(&self) -> u32 {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift::host(runtime = "teleport"))]
    //~^ ERROR rydshift: the runtime has no host operation `teleport`
    pub fn teleport(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift::host(static_method = "Math"))]
    //~^ ERROR rydshift: `Math` is not of the form `Interface.member`
    pub fn random(&self) -> f64 {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift::host(detect_arguments = "{mode}"))]
    //~^ ERROR rydshift: probes are not a list of them: invalid type: map
    pub fn mode(&self) -> Option<Proof> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift::host(detect_arguments = r#"[{"call":{"Constructor":{"interface":"Reader"}},"leading":[],"route":[],"value":null,"trailing":0}]"#))]
    //~^ ERROR rydshift: a probe of an argument itself names the enumeration's value it hands
    pub fn fast(&self) -> Option<Proof> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift::host(detect_arguments = r#"[{"call":{"Constructor":{"interface":"Reader"}},"leading":[],"route":[],"value":"fast","trailing":0,"size":1}]"#))]
    //~^ ERROR rydshift: probes are not a list of them: unknown field `size`
    pub fn sized(&self) -> Option<Proof> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift::host(detect_arguments = "[]"))]
    //~^ ERROR rydshift: a feature detected by probes has one or more
    pub fn unprobed(&self) -> Option<Proof> {
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy)]
pub struct Proof {
    _detected: (),
}

#[cfg_attr(rydshift, rydshift::host(dictionary))]
pub struct Options {
    #[cfg_attr(rydshift, rydshift::host(name = "mode"))]
    //~^ ERROR rydshift: `name` is not a host attribute of a field
    pub mode: Option<String>,
}

#[cfg_attr(rydshift, rydshift::host(enumeration))]
pub enum Mode {
    #[cfg_attr(rydshift, rydshift::host(member = "fast"))]
    //~^ ERROR rydshift: `member` is not a host attribute of a variant
    Fast,
}

#[cfg_attr(rydshift, rydshift::host(handles))]
pub trait Handle {}

#[cfg_attr(rydshift, rydshift::host(interfaces))]
//~^ ERROR rydshift: `interfaces` is not a host attribute of a trait
pub trait Handles {}
