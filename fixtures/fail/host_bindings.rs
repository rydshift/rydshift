//@ backend: typescript
// Host bindings whose Rust types do not say what the platform's operation takes or gives.

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::web(interface = "Thing"))]
pub struct Thing {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(promise))]
pub struct Promised<T> {
    pub absent: Absent,
    settles: std::marker::PhantomData<T>,
}

#[cfg_attr(rydshift, rydshift_tool::web(promise))]
pub struct Unsettled {
    pub absent: Absent,
}

pub fn hold(promise: &Unsettled) -> bool {
    //~^ ERROR rydshift: the crate's promise future names what it settles to
    let _ = promise;
    //~^ ERROR rydshift: the crate's promise future names what it settles to
    true
}

pub struct Place {
    pub x: u32,
}

#[cfg_attr(rydshift, rydshift_tool::web(dom_exception = "SyntaxError"))]
pub struct SyntaxError(pub Thing);

#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
pub struct Options {
    pub mode: Option<String>,
    //~^ ERROR rydshift: a field of a dictionary names its member: `rydshift_tool::web(member = "..")`
}

#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
pub struct Point {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "x"))]
    pub x: f64,
}

#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
pub enum Mode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "fast"))]
    Fast,
    Slow,
    //~^ ERROR rydshift: a variant of an enumeration names its string: `rydshift_tool::web(value = "..")`
}

#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
pub enum Speed {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "fast"))]
    Fast(u8),
    //~^ ERROR rydshift: `u8` is not a feature's token
}

#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
pub enum Pace {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "steady"))]
    Steady(Proof, Proof),
    //~^ ERROR rydshift: a variant of an enumeration holds nothing, or the token of the feature its string is
}

#[cfg_attr(rydshift, rydshift_tool::web(detected))]
pub struct Lone<T> {
    //~^ ERROR rydshift: a detected value is a struct of the feature's token and the value
    pub value: T,
}

#[cfg_attr(rydshift, rydshift_tool::web(detected))]
pub struct Unproven<T> {
    pub feature: u8,
    pub value: T,
}

#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct Corner {
    pub x: f64,
    pub y: f64,
}

#[cfg_attr(rydshift, rydshift_tool::web(union))]
pub enum Either {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "thing"))]
    Thing(Thing),
    //~^ ERROR rydshift: a variant of a union is told apart by the type it holds, and takes no host attribute
    Text(String),
}

#[cfg_attr(rydshift, rydshift_tool::web(union))]
pub enum Pair {
    Both(String, String),
    //~^ ERROR rydshift: a variant of a union holds one value
}

#[cfg_attr(rydshift, rydshift_tool::web(union))]
pub enum Proved {
    Proof(Proof),
    //~^ ERROR rydshift: a variant of a union holds a value of the platform, and `Proof` is none
    Text(String),
}

#[cfg_attr(rydshift, rydshift_tool::web(union))]
pub enum Untold {
    First(Point),
    Second(Point),
}

#[cfg_attr(rydshift, rydshift_tool::web(exceptions))]
pub enum Failures {
    Syntax(Thing),
    //~^ ERROR rydshift: a variant of exceptions holds the exception and says how it is told: `rydshift_tool::web(dom_exception = "..")` or `error`
}

#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy)]
pub struct Proof {
    _detected: (),
}

#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
pub struct Handlers {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "onload"))]
    pub onload: Option<Box<dyn FnMut()>>,
}

#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
pub struct Proven {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "proof"))]
    pub proof: Proof,
}

#[cfg_attr(rydshift, rydshift_tool::web(function))]
pub struct JsFunction {
    pub absent: Absent,
}

impl Thing {
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size() -> u32 {
        //~^ ERROR rydshift: this host binding does not take the parameters its operation does
        0
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "log", variadic))]
    pub fn log(&self, last: u32) {
        //~^ ERROR rydshift: a variadic host binding takes a slice last
        let _ = last;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "parse", throws))]
    pub fn parse(&self) -> u32 {
        //~^ ERROR rydshift: a host binding that throws gives a `Result`
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "load", promise))]
    pub fn load(&self) -> u32 {
        //~^ ERROR rydshift: a host binding of a promise gives the crate's promise future
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "check", throws))]
    pub fn check(&self) -> Result<u32, u32> {
        //~^ ERROR rydshift: `u32` is not what a binding that throws gives: exceptions, one exception or `JsError`
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "settle", promise))]
    pub fn settle(&self) -> Promised<()> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Thing"))]
    pub fn detect(&self) -> bool {
        //~^ ERROR rydshift: feature detection gives `Option` of a token whose fields are all `()`
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "letter"))]
    pub fn letter(&self, letter: char) {
        let _ = letter;
        match self.absent {}
    }

    // A struct of the crate no attribute says the platform form of.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "placed"))]
    pub fn placed(&self, place: Place) {
        //~^ ERROR rydshift: a value of `Place` does not cross to the platform
        let _ = place;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "configure"))]
    pub fn configure(&self, options: &Options) {
        let _ = options;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "run"))]
    pub fn run(&self, mode: Mode) {
        let _ = mode;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "run"))]
    pub fn speed(&self, speed: Speed) {
        let _ = speed;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "run"))]
    pub fn pace(&self, pace: Pace) {
        let _ = pace;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "run"))]
    pub fn alone(&self, mode: Lone<String>) {
        let _ = mode;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "run"))]
    pub fn unproven(&self, mode: Unproven<String>) {
        //~^ ERROR rydshift: `u8` is not a feature's token
        let _ = mode;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "place"))]
    pub fn place(&self, corner: Corner, scale: f64) {
        //~^ ERROR rydshift: an operation's arguments are the last parameter of its binding, and nothing else holds them
        let _ = (corner, scale);
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "corner"))]
    pub fn corner(&self) -> Corner {
        //~^ ERROR rydshift: an operation's arguments are the last parameter of its binding, and nothing else holds them
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "take"))]
    pub fn take(&self, either: Either) {
        let _ = either;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "pair"))]
    pub fn pair(&self, pair: Pair) {
        let _ = pair;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "proved"))]
    pub fn proved(&self, proved: Proved) {
        let _ = proved;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "give"))]
    pub fn give(&self) -> Untold {
        //~^ ERROR rydshift: the platform gives `Untold`, which holds a union with members WebIDL calls indistinguishable, and nothing in its value tells which it is
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "raise"))]
    pub fn raise(&self, error: SyntaxError) {
        //~^ ERROR rydshift: an exception crosses only as what a binding that throws gives
        let _ = error;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "fail", throws))]
    pub fn fail(&self) -> Result<(), Failures> {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "callback"))]
    pub fn listen(&self, closure: Box<dyn FnMut(Point)>) -> JsFunction {
        let _ = closure;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "callback"))]
    pub fn receive(&self, closure: Box<dyn FnMut(Untold)>) -> JsFunction {
        //~^ ERROR rydshift: the platform gives `Untold`, which holds a union with members WebIDL calls indistinguishable, and nothing in its value tells which it is
        let _ = closure;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "handlers"))]
    pub fn handlers(&self) -> Handlers {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "proven"))]
    pub fn proven(&self) -> Proven {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "prove"))]
    pub fn prove(&self, proven: &Proven) {
        let _ = proven;
        match self.absent {}
    }
}
