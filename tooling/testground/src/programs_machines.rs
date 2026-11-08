//! Covers: fixtures::program_state_machine.
//! State machines as programs: matched on their state and event together, with guards and early
//! returns, a default variant, a history linked through boxes, and observers shared as
//! `Rc<RefCell<dyn Observer>>`.

use std::cell::RefCell;
use std::rc::Rc;

trait Observer {
    fn update(&mut self, machine: &str, transition: &str);
}

#[derive(Default)]
struct EventLog(Vec<String>);

impl Observer for EventLog {
    fn update(&mut self, machine: &str, transition: &str) {
        self.0.push(format!("{machine}: {transition}"));
    }
}

#[derive(Default)]
struct EventCounter(usize);

impl Observer for EventCounter {
    fn update(&mut self, _machine: &str, _transition: &str) {
        self.0 += 1;
    }
}

type Observers = Vec<Rc<RefCell<dyn Observer>>>;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Light {
    #[default]
    Red,
    Green,
    Yellow,
    Flashing,
}

#[derive(Clone, Copy, Debug)]
enum Signal {
    Timer,
    Emergency,
    Reset,
}

struct History {
    description: String,
    previous: Option<Box<History>>,
}

#[derive(Default)]
struct Traffic {
    state: Light,
    history: Option<Box<History>>,
    observers: Observers,
}

impl Traffic {
    fn dispatch(&mut self, signal: Signal) {
        let old = self.state;
        self.state = match (self.state, signal) {
            (Light::Red, Signal::Timer) => Light::Green,
            (Light::Green, Signal::Timer) => Light::Yellow,
            (Light::Yellow, Signal::Timer) => Light::Red,
            (_, Signal::Emergency) => Light::Flashing,
            (Light::Flashing, Signal::Reset) => Light::Red,
            (state, Signal::Reset | Signal::Timer) => state,
        };
        let description = format!("{old:?} -> {:?} on {signal:?}", self.state);
        self.history = Some(Box::new(History {
            description: description.clone(),
            previous: self.history.take(),
        }));
        for observer in &self.observers {
            observer.borrow_mut().update("traffic", &description);
        }
    }

    fn history(&self) -> Vec<&str> {
        let mut result = Vec::new();
        let mut current = self.history.as_deref();
        while let Some(item) = current {
            result.push(item.description.as_str());
            current = item.previous.as_deref();
        }
        result.reverse();
        result
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
enum Vending {
    #[default]
    Idle,
    Credit(u32),
    Dispensing {
        item: String,
        change: u32,
    },
    OutOfService,
}

enum Press {
    Insert(u32),
    Select { item: String, price: u32 },
    Dispensed,
    Cancel,
    Fault,
}

#[derive(Debug)]
pub enum Refusal {
    InsertMoney,
    NotEnough { price: u32, credit: u32 },
    Busy,
    Unavailable,
}

fn vend(state: &mut Vending, press: Press, observers: &Observers) -> Result<u32, Refusal> {
    let before = state.clone();
    let (next, returned) = match (&*state, press) {
        (Vending::Idle, Press::Insert(amount)) => (Vending::Credit(amount), 0),
        (Vending::Credit(credit), Press::Insert(amount)) => (Vending::Credit(credit + amount), 0),
        (Vending::Idle, Press::Select { .. }) => return Err(Refusal::InsertMoney),
        (Vending::Credit(credit), Press::Select { item, price }) if *credit >= price => (
            Vending::Dispensing {
                item,
                change: credit - price,
            },
            0,
        ),
        (Vending::Credit(credit), Press::Select { price, .. }) => {
            return Err(Refusal::NotEnough {
                price,
                credit: *credit,
            });
        }
        (Vending::Dispensing { change, .. }, Press::Dispensed) => (Vending::Idle, *change),
        (Vending::Credit(credit), Press::Cancel) => (Vending::Idle, *credit),
        (_, Press::Fault) => (Vending::OutOfService, 0),
        (Vending::OutOfService, _) => return Err(Refusal::Unavailable),
        _ => return Err(Refusal::Busy),
    };
    *state = next;
    for observer in observers {
        observer
            .borrow_mut()
            .update("vending", &format!("{before:?} -> {state:?}"));
    }
    Ok(returned)
}

fn machines() {
    let log = Rc::new(RefCell::new(EventLog::default()));
    let counter = Rc::new(RefCell::new(EventCounter::default()));
    let observers: Observers = vec![log.clone(), counter.clone()];
    let mut traffic = Traffic {
        observers: observers.clone(),
        ..Traffic::default()
    };
    for signal in [
        Signal::Timer,
        Signal::Timer,
        Signal::Emergency,
        Signal::Timer,
        Signal::Reset,
    ] {
        traffic.dispatch(signal);
    }
    println!("{:?} {:?}", traffic.state, traffic.history());
    let mut state = Vending::default();
    let tea = || Press::Select {
        item: "tea".to_owned(),
        price: 125,
    };
    for press in [
        tea(),
        Press::Insert(100),
        tea(),
        Press::Insert(50),
        tea(),
        Press::Insert(5),
        Press::Dispensed,
        Press::Insert(80),
        Press::Cancel,
        Press::Fault,
        Press::Insert(20),
    ] {
        print!("{:?} ", vend(&mut state, press, &observers));
    }
    println!("{state:?} {} {:?}", counter.borrow().0, log.borrow().0);
}

pub fn main() {
    machines();
}
