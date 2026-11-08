//! Covers: fixtures::complete_example, fixtures::user_management.
//! A program of records: structs of structs with options, enums whose variants hold structs and
//! other enums, updated through nested method calls and matched by references in a tuple, an
//! operator on a newtype, and `Display` and `Error` for an error enum.

use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Display};
use std::ops::Add;

type UserId = u128;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Cents(u64);

impl Add for Cents {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Cents(self.0 + other.0)
    }
}

#[derive(Clone, Copy, Debug)]
enum Tier {
    Free,
    Premium,
    Business,
    Admin,
}

#[derive(Debug)]
struct Preferences {
    email: bool,
    marketing: bool,
    digest: bool,
}

impl Preferences {
    fn new() -> Self {
        Preferences {
            email: true,
            marketing: false,
            digest: true,
        }
    }

    fn enable_all(&mut self) {
        self.email = true;
        self.marketing = true;
        self.digest = true;
    }

    fn disable_marketing(&mut self) {
        self.marketing = false;
        self.digest = false;
    }
}

#[derive(Debug)]
struct Account {
    id: UserId,
    name: String,
    phone: Option<String>,
    tier: Tier,
    balance: Cents,
    preferences: Preferences,
    settings: BTreeMap<String, String>,
}

#[derive(Debug, PartialEq)]
enum AppError {
    NotFound,
    Invalid(String),
    Io { code: i32, reason: String },
}

impl Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotFound => write!(formatter, "NotFound"),
            AppError::Invalid(text) => write!(formatter, "Invalid({text})"),
            AppError::Io { code, reason } => write!(formatter, "Io({code}, {reason})"),
        }
    }
}

impl std::error::Error for AppError {}

impl Account {
    fn register(id: UserId, name: &str, email: &str) -> Result<Self, AppError> {
        if !(email.contains('@') && email.contains(".com")) {
            return Err(AppError::Invalid(email.to_owned()));
        }
        if name.len() < 3 {
            return Err(AppError::Io {
                code: 3,
                reason: "name too short".to_owned(),
            });
        }
        Ok(Account {
            id,
            name: name.to_owned(),
            phone: None,
            tier: Tier::Free,
            balance: Cents::default(),
            preferences: Preferences::new(),
            settings: BTreeMap::from([("theme".to_owned(), "dark".to_owned())]),
        })
    }

    fn upgrade(&mut self, tier: Tier) -> bool {
        match (&self.tier, &tier) {
            (Tier::Free, Tier::Premium | Tier::Business) | (Tier::Premium, Tier::Business) => {
                self.tier = tier;
                true
            }
            _ => false,
        }
    }

    fn points(&self, purchase: f64) -> i32 {
        let base = (purchase / 10.0) as i32;
        let multiplier = match self.tier {
            Tier::Free => 1.0,
            Tier::Premium => 1.5,
            Tier::Business => 2.0,
            Tier::Admin => 3.0,
        };
        (base as f64 * multiplier) as i32
    }

    fn update(&mut self, name: Option<String>, phone: Option<String>) {
        if let Some(name) = name {
            self.name = name;
        }
        if let Some(phone) = phone {
            self.phone = Some(phone);
        }
    }
}

enum Method {
    Card { number: String, holder: String },
    Wallet(String),
}

enum Event {
    Registered { account: Account },
    Upgraded { id: UserId, tier: Tier },
    Paid { amount: Cents, method: Method },
    Alert { id: UserId, message: String },
}

fn describe(event: Event) -> String {
    match event {
        Event::Registered { account } => format!("registered {}", account.name),
        Event::Upgraded { id, tier } => {
            let kind = match tier {
                Tier::Free => "free",
                Tier::Premium => "premium",
                Tier::Business => "business",
                Tier::Admin => "admin",
            };
            format!("upgraded {id} {kind}")
        }
        Event::Paid {
            amount,
            method: Method::Card { number, holder },
        } => format!("card {} {number} {holder}", amount.0),
        Event::Paid {
            amount,
            method: Method::Wallet(wallet),
        } => format!("wallet {} {wallet}", amount.0),
        Event::Alert { id, message } if message.is_empty() => format!("alert {id}"),
        Event::Alert { id, message } => format!("alert {id}: {message}"),
    }
}

fn lookup(accounts: &HashMap<UserId, Account>, id: UserId) -> Result<&Account, AppError> {
    accounts.get(&id).ok_or(AppError::NotFound)
}

fn records() {
    let mut account = Account::register(7, "john_doe", "john@example.com")
        .unwrap_or_else(|error| panic!("{error}"));
    account.balance = account.balance + Cents(2500);
    println!(
        "{} {:?} {:?}",
        account.points(199.99),
        Account::register(1, "ab", "a@b.com").err(),
        Account::register(1, "abc", "invalid").map(|account| account.name)
    );
    account.preferences.enable_all();
    account.preferences.disable_marketing();
    account.update(Some("Augusta".to_owned()), None);
    account.update(None, Some("555-0100".to_owned()));
    println!(
        "{} {} {:?} {:?}",
        account.upgrade(Tier::Premium),
        account.upgrade(Tier::Admin),
        account.tier,
        account.preferences
    );
    for tier in [Tier::Free, Tier::Premium, Tier::Business, Tier::Admin] {
        account.tier = tier;
        print!("{} ", account.points(100.0));
    }
    println!("{account:?} {:?}", account.settings.get("theme"));
    let events = [
        Event::Upgraded {
            id: 2,
            tier: Tier::Business,
        },
        Event::Paid {
            amount: Cents(100),
            method: Method::Card {
                number: "1111".to_owned(),
                holder: "Ada".to_owned(),
            },
        },
        Event::Paid {
            amount: Cents(5),
            method: Method::Wallet("wallet".to_owned()),
        },
        Event::Alert {
            id: 3,
            message: String::new(),
        },
        Event::Alert {
            id: 3,
            message: "new device".to_owned(),
        },
        Event::Registered { account },
    ];
    println!("{:?}", events.map(describe));
    let mut accounts = HashMap::new();
    if let Ok(registered) = Account::register(9, "grace", "grace@example.com") {
        accounts.insert(registered.id, registered);
    }
    println!(
        "{:?} {:?}",
        lookup(&accounts, 9).map(|account| &account.name),
        lookup(&accounts, 8).map(|account| &account.name)
    );
}

pub fn main() {
    records();
}
