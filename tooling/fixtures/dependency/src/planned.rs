//! A trait whose requirements alone name the types beside it: what re-exports only the trait
//! reaches them through what it declares.

/// What a planner starts from, the type of a constant it requires.
#[derive(Clone, Copy, Debug)]
pub struct Stage(pub u8);

/// What a planner is asked about.
#[derive(Debug)]
pub struct Deadline {
    pub days: u32,
}

/// What a planner answers, of its own type.
pub struct Plan<'planner, Planner: Planned> {
    pub planner: &'planner Planner,
    pub stages: Vec<Stage>,
}

/// What bounds a type a planner names.
pub trait Costed {
    fn cost(&self) -> Cost;
}

pub struct Cost(pub u64);

pub trait Planned: Sized {
    const FIRST: Stage;
    type Step: Costed;

    fn plan(&self, until: Deadline) -> Plan<'_, Self>;

    fn steps(&self) -> Vec<Self::Step>;
}
