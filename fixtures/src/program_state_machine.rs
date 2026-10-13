use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

trait Observer {
    fn update(&mut self, machine: &str, transition: &str);
}

#[derive(Debug, Default)]
struct EventLog {
    messages: Vec<String>,
}

impl Observer for EventLog {
    fn update(&mut self, machine: &str, transition: &str) {
        self.messages.push(format!("{machine}: {transition}"));
    }
}

#[derive(Debug, Default)]
struct EventCounter {
    count: usize,
}

impl Observer for EventCounter {
    fn update(&mut self, _machine: &str, _transition: &str) {
        self.count += 1;
    }
}

type SharedObserver = Rc<RefCell<dyn Observer>>;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum TrafficState {
    #[default]
    Red,
    Green,
    Yellow,
    Flashing,
}

impl fmt::Display for TrafficState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Red => "red",
            Self::Green => "green",
            Self::Yellow => "yellow",
            Self::Flashing => "flashing",
        };
        formatter.write_str(name)
    }
}

#[derive(Debug, Clone, Copy)]
enum TrafficEvent {
    Timer,
    Emergency,
    Reset,
}

#[derive(Debug)]
struct History {
    description: String,
    previous: Option<Box<History>>,
}

#[derive(Default)]
struct TrafficLight {
    state: TrafficState,
    history: Option<Box<History>>,
    observers: Vec<SharedObserver>,
}

impl TrafficLight {
    fn subscribe(&mut self, observer: SharedObserver) {
        self.observers.push(observer);
    }

    fn dispatch(&mut self, event: TrafficEvent) {
        let old = self.state;
        self.state = match (self.state, event) {
            (TrafficState::Red, TrafficEvent::Timer) => TrafficState::Green,
            (TrafficState::Green, TrafficEvent::Timer) => TrafficState::Yellow,
            (TrafficState::Yellow, TrafficEvent::Timer) => TrafficState::Red,
            (_, TrafficEvent::Emergency) => TrafficState::Flashing,
            (TrafficState::Flashing, TrafficEvent::Reset) => TrafficState::Red,
            (state, TrafficEvent::Reset | TrafficEvent::Timer) => state,
        };
        let description = format!("{old} -> {} on {event:?}", self.state);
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

#[derive(Debug, Default, Clone, PartialEq, Eq)]
enum VendingState {
    #[default]
    Idle,
    HasCredit(u32),
    Dispensing {
        item: String,
        change: u32,
    },
    OutOfService,
}

#[derive(Debug)]
enum VendingEvent {
    Insert(u32),
    Select { item: String, price: u32 },
    Dispensed,
    Cancel,
    Fault,
    Repair,
}

#[derive(Debug, PartialEq, Eq)]
enum VendingError {
    InsertMoney,
    NotEnough { price: u32, credit: u32 },
    Busy,
    Unavailable,
}

#[derive(Default)]
struct VendingMachine {
    state: VendingState,
    sales: Vec<(String, u32)>,
    observers: Vec<SharedObserver>,
}

impl VendingMachine {
    fn subscribe(&mut self, observer: SharedObserver) {
        self.observers.push(observer);
    }

    fn dispatch(&mut self, event: VendingEvent) -> Result<u32, VendingError> {
        let before = self.state.clone();
        let (next, returned) = match (&self.state, event) {
            (VendingState::Idle, VendingEvent::Insert(amount)) => {
                (VendingState::HasCredit(amount), 0)
            }
            (VendingState::HasCredit(credit), VendingEvent::Insert(amount)) => {
                (VendingState::HasCredit(credit + amount), 0)
            }
            (VendingState::Idle, VendingEvent::Select { .. }) => {
                return Err(VendingError::InsertMoney);
            }
            (VendingState::HasCredit(credit), VendingEvent::Select { item, price })
                if *credit >= price =>
            {
                self.sales.push((item.clone(), price));
                (
                    VendingState::Dispensing {
                        item,
                        change: credit - price,
                    },
                    0,
                )
            }
            (VendingState::HasCredit(credit), VendingEvent::Select { price, .. }) => {
                return Err(VendingError::NotEnough {
                    price,
                    credit: *credit,
                });
            }
            (VendingState::Dispensing { change, .. }, VendingEvent::Dispensed) => {
                (VendingState::Idle, *change)
            }
            (VendingState::HasCredit(credit), VendingEvent::Cancel) => {
                (VendingState::Idle, *credit)
            }
            (_, VendingEvent::Fault) => (VendingState::OutOfService, 0),
            (VendingState::OutOfService, VendingEvent::Repair) => (VendingState::Idle, 0),
            (VendingState::OutOfService, _) => return Err(VendingError::Unavailable),
            _ => return Err(VendingError::Busy),
        };
        self.state = next;
        let description = format!("{before:?} -> {:?}", self.state);
        for observer in &self.observers {
            observer.borrow_mut().update("vending", &description);
        }
        Ok(returned)
    }
}

pub fn main() {
    let log = Rc::new(RefCell::new(EventLog::default()));
    let counter = Rc::new(RefCell::new(EventCounter::default()));
    let mut traffic = TrafficLight::default();
    traffic.subscribe(log.clone());
    traffic.subscribe(counter.clone());
    for event in [
        TrafficEvent::Timer,
        TrafficEvent::Timer,
        TrafficEvent::Emergency,
        TrafficEvent::Timer,
        TrafficEvent::Reset,
    ] {
        traffic.dispatch(event);
    }
    println!("traffic state {}", traffic.state);
    println!("traffic history {:?}", traffic.history());

    let mut vending = VendingMachine::default();
    vending.subscribe(log.clone());
    vending.subscribe(counter.clone());
    println!(
        "select early {:?}",
        vending.dispatch(VendingEvent::Select {
            item: "tea".to_owned(),
            price: 125,
        })
    );
    println!("insert {:?}", vending.dispatch(VendingEvent::Insert(100)));
    println!(
        "short {:?}",
        vending.dispatch(VendingEvent::Select {
            item: "tea".to_owned(),
            price: 125,
        })
    );
    println!("more {:?}", vending.dispatch(VendingEvent::Insert(50)));
    println!(
        "choose {:?}",
        vending.dispatch(VendingEvent::Select {
            item: "tea".to_owned(),
            price: 125,
        })
    );
    println!("dispense {:?}", vending.dispatch(VendingEvent::Dispensed));
    println!("credit {:?}", vending.dispatch(VendingEvent::Insert(80)));
    println!("cancel {:?}", vending.dispatch(VendingEvent::Cancel));
    println!("fault {:?}", vending.dispatch(VendingEvent::Fault));
    println!(
        "unavailable {:?}",
        vending.dispatch(VendingEvent::Insert(20))
    );
    println!("repair {:?}", vending.dispatch(VendingEvent::Repair));
    println!("sales {:?}", vending.sales);
    println!("observed {} events", counter.borrow().count);
    println!("log {:?}", log.borrow().messages);
}
