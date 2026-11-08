//! Covers: fixtures::program_bank, fixtures::program_inventory.
//! A shop as a program: accounts behind a trait with default methods over a ledger, held as
//! `Box<dyn Account>` and checked by boxed predicates on `&dyn Account`, with checked arithmetic
//! and errors that implement `Display` and `Error`; and an inventory that returns a receipt it
//! keeps, errors with a `source` converted by `From` and carried as `Box<dyn Error>`, and sorted
//! reports.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::fmt;

#[derive(Debug)]
enum Entry {
    Deposit { cents: i64, note: String },
    Withdrawal { cents: i64, note: String },
    Interest { cents: i64, rate: f64 },
    Fee { cents: i64 },
}

impl Entry {
    fn signed(&self) -> i64 {
        match self {
            Self::Deposit { cents, .. } | Self::Interest { cents, .. } => *cents,
            Self::Withdrawal { cents, .. } | Self::Fee { cents } => -*cents,
        }
    }

    fn label(&self) -> &str {
        match self {
            Self::Deposit { note, .. } | Self::Withdrawal { note, .. } => note,
            Self::Interest { .. } => "interest",
            Self::Fee { .. } => "fee",
        }
    }
}

#[derive(Debug)]
enum BankError {
    InvalidAmount(i64),
    InsufficientFunds { available: i64, requested: i64 },
    Overflow,
}

impl fmt::Display for BankError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAmount(cents) => write!(formatter, "invalid amount: {cents} cents"),
            Self::InsufficientFunds {
                available,
                requested,
            } => write!(
                formatter,
                "insufficient funds: {available} available, {requested} requested"
            ),
            Self::Overflow => write!(formatter, "balance arithmetic overflow"),
        }
    }
}

impl Error for BankError {}

struct Ledger {
    owner: String,
    balance: i64,
    entries: Vec<Entry>,
}

impl Ledger {
    fn record(&mut self, entry: Entry) -> Result<(), BankError> {
        let cents = entry.signed();
        if cents == 0 {
            return Err(BankError::InvalidAmount(cents));
        }
        let balance = self.balance.checked_add(cents).ok_or(BankError::Overflow)?;
        if balance < 0 {
            return Err(BankError::InsufficientFunds {
                available: self.balance,
                requested: -cents,
            });
        }
        self.balance = balance;
        self.entries.push(entry);
        Ok(())
    }
}

trait Account {
    fn ledger(&self) -> &Ledger;

    fn ledger_mut(&mut self) -> &mut Ledger;

    fn kind(&self) -> &str;

    fn deposit(&mut self, cents: i64, note: &str) -> Result<(), BankError> {
        self.ledger_mut().record(Entry::Deposit {
            cents,
            note: note.to_owned(),
        })
    }

    fn withdraw(&mut self, cents: i64, note: &str) -> Result<(), BankError> {
        self.ledger_mut().record(Entry::Withdrawal {
            cents,
            note: note.to_owned(),
        })
    }

    fn summary(&self) -> String {
        format!(
            "{} {}: {}",
            self.kind(),
            self.ledger().owner,
            money(self.ledger().balance)
        )
    }
}

struct Checking {
    ledger: Ledger,
    free: usize,
    withdrawals: usize,
}

impl Checking {
    fn purchase(&mut self, cents: i64, merchant: &str) -> Result<(), BankError> {
        self.withdraw(cents, merchant)?;
        self.withdrawals += 1;
        if self.withdrawals > self.free {
            self.ledger.record(Entry::Fee { cents: 75 })?;
        }
        Ok(())
    }
}

impl Account for Checking {
    fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    fn ledger_mut(&mut self) -> &mut Ledger {
        &mut self.ledger
    }

    fn kind(&self) -> &str {
        "checking"
    }
}

struct Savings {
    ledger: Ledger,
    rate: f64,
}

impl Account for Savings {
    fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    fn ledger_mut(&mut self) -> &mut Ledger {
        &mut self.ledger
    }

    fn kind(&self) -> &str {
        "savings"
    }
}

fn ledger(owner: &str, cents: i64) -> Ledger {
    Ledger {
        owner: owner.to_owned(),
        balance: cents,
        entries: vec![Entry::Deposit {
            cents,
            note: "opening".to_owned(),
        }],
    }
}

fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    format!(
        "{sign}${}.{:02}",
        cents.unsigned_abs() / 100,
        cents.unsigned_abs() % 100
    )
}

type Rule = (&'static str, Box<dyn Fn(&dyn Account) -> bool>);

fn bank() -> Result<(), BankError> {
    let mut checking = Checking {
        ledger: ledger("Avery", 25_000),
        free: 1,
        withdrawals: 0,
    };
    checking.deposit(2_500, "paycheck")?;
    checking.purchase(3_499, "grocer")?;
    checking.purchase(850, "bookshop")?;
    println!(
        "{:?} {:?}",
        checking.purchase(99_999, "spaceship").err(),
        checking
            .deposit(0, "nothing")
            .map_err(|error| error.to_string())
    );
    let mut savings = Savings {
        ledger: ledger("Blair", 100_000),
        rate: 0.048,
    };
    let interest = (savings.ledger.balance as f64 * savings.rate / 12.0).round() as i64;
    savings.ledger.record(Entry::Interest {
        cents: interest,
        rate: savings.rate,
    })?;
    let accounts: Vec<Box<dyn Account>> = vec![Box::new(checking), Box::new(savings)];
    let rules: [Rule; 2] = [
        ("positive", Box::new(|account| account.ledger().balance > 0)),
        (
            "cushion",
            Box::new(|account| account.ledger().balance >= 50_000),
        ),
    ];
    for account in &accounts {
        let results: Vec<(&str, bool)> = rules
            .iter()
            .map(|(name, check)| (*name, check(account.as_ref())))
            .collect();
        println!("{} {results:?}", account.summary());
        for entry in &account.ledger().entries {
            match entry {
                Entry::Interest { rate, .. } => println!(
                    "  {} {} rate={rate:.3}",
                    entry.label(),
                    money(entry.signed())
                ),
                _ => println!("  {} {}", entry.label(), money(entry.signed())),
            }
        }
    }
    println!(
        "{}",
        money(
            accounts
                .iter()
                .map(|account| account.ledger().balance)
                .filter(|balance| *balance > 0)
                .sum()
        )
    );
    Ok(())
}

#[derive(Clone, Debug)]
struct Product {
    sku: String,
    price: u64,
    quantity: u32,
}

struct Receipt {
    number: u32,
    lines: Vec<(String, u32, u64)>,
    total: u64,
}

#[derive(Debug)]
enum InventoryError {
    Duplicate(String),
    Unknown(String),
    Insufficient {
        sku: String,
        requested: u32,
        available: u32,
    },
}

impl fmt::Display for InventoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate(sku) => write!(formatter, "duplicate SKU {sku}"),
            Self::Unknown(sku) => write!(formatter, "unknown SKU {sku}"),
            Self::Insufficient {
                sku,
                requested,
                available,
            } => write!(
                formatter,
                "insufficient stock for {sku}: requested {requested}, available {available}"
            ),
        }
    }
}

impl Error for InventoryError {}

#[derive(Debug)]
enum AppError {
    Inventory(InventoryError),
    Input(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inventory(error) => write!(formatter, "inventory error: {error}"),
            Self::Input(message) => write!(formatter, "invalid input: {message}"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Inventory(error) => Some(error),
            Self::Input(_) => None,
        }
    }
}

impl From<InventoryError> for AppError {
    fn from(error: InventoryError) -> Self {
        Self::Inventory(error)
    }
}

#[derive(Default)]
struct Inventory {
    products: HashMap<String, Product>,
    orders: Vec<Receipt>,
    sold: BTreeMap<String, u32>,
}

impl Inventory {
    fn add(&mut self, product: Product) -> Result<(), InventoryError> {
        if self.products.contains_key(&product.sku) {
            return Err(InventoryError::Duplicate(product.sku));
        }
        self.products.insert(product.sku.clone(), product);
        Ok(())
    }

    fn order(&mut self, lines: Vec<(String, u32)>) -> Result<&Receipt, InventoryError> {
        for (sku, quantity) in &lines {
            let product = self
                .products
                .get(sku)
                .ok_or_else(|| InventoryError::Unknown(sku.clone()))?;
            if product.quantity < *quantity {
                return Err(InventoryError::Insufficient {
                    sku: sku.clone(),
                    requested: *quantity,
                    available: product.quantity,
                });
            }
        }
        let mut receipt = Receipt {
            number: 1001 + u32::try_from(self.orders.len()).unwrap_or(0),
            lines: Vec::new(),
            total: 0,
        };
        for (sku, quantity) in lines {
            let product = self
                .products
                .get_mut(&sku)
                .ok_or_else(|| InventoryError::Unknown(sku.clone()))?;
            product.quantity -= quantity;
            receipt.total += product.price * u64::from(quantity);
            receipt
                .lines
                .push((sku.clone(), quantity, product.price * u64::from(quantity)));
            *self.sold.entry(sku).or_default() += quantity;
        }
        receipt
            .lines
            .sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
        self.orders.push(receipt);
        Ok(self.orders.last().expect("the receipt was just appended"))
    }
}

fn parse_order(source: &str) -> Result<Vec<(String, u32)>, Box<dyn Error>> {
    let mut lines = Vec::new();
    for field in source.split(',') {
        let (sku, quantity) = field
            .trim()
            .split_once(':')
            .ok_or_else(|| AppError::Input(field.trim().to_owned()))?;
        lines.push((sku.trim().to_owned(), quantity.trim().parse::<u32>()?));
    }
    Ok(lines)
}

fn place(inventory: &mut Inventory, source: &str) -> Result<u64, Box<dyn Error>> {
    let lines = parse_order(source)?;
    Ok(inventory.order(lines).map_err(AppError::from)?.total)
}

fn shop() {
    let mut inventory = Inventory::default();
    for (sku, price, quantity) in [
        ("PEN", 125, 20),
        ("BOOK", 450, 8),
        ("BAG", 1299, 3),
        ("PEN", 1, 1),
    ] {
        print!(
            "{:?} ",
            inventory
                .add(Product {
                    sku: sku.to_owned(),
                    price,
                    quantity
                })
                .map_err(|error| error.to_string())
        );
    }
    println!();
    for source in [
        "PEN:3, BOOK:2",
        "BAG:1,PEN:2",
        "PEN:many",
        "PEN",
        "TAPE:1",
        "BAG:9",
    ] {
        let placed = place(&mut inventory, source);
        println!(
            "{source} {:?} {:?}",
            placed.as_ref().map_err(ToString::to_string),
            placed
                .as_ref()
                .err()
                .and_then(|error| error.source())
                .map(ToString::to_string)
        );
    }
    println!(
        "{:?}",
        inventory
            .orders
            .iter()
            .map(|receipt| (receipt.number, receipt.total, &receipt.lines))
            .collect::<Vec<_>>()
    );
    let mut stock: Vec<&Product> = inventory.products.values().collect();
    stock.sort_by_key(|product| (product.quantity, product.sku.as_str()));
    let mut sold: Vec<(&str, u32)> = inventory
        .sold
        .iter()
        .map(|(sku, quantity)| (sku.as_str(), *quantity))
        .collect();
    sold.sort_by_key(|(sku, quantity)| (Reverse(*quantity), *sku));
    let by_price = |left: &&Product, right: &&Product| {
        left.price
            .cmp(&right.price)
            .then_with(|| left.sku.cmp(&right.sku))
    };
    let mut catalog: Vec<&Product> = inventory.products.values().collect();
    catalog.sort_by(by_price);
    println!(
        "{stock:?} {sold:?} {:?}",
        catalog
            .iter()
            .map(|product| &product.sku)
            .collect::<Vec<_>>()
    );
}

pub fn main() {
    if let Err(error) = bank() {
        println!("unexpected {error}");
    }
    shop();
}

pub fn panic_case_overdraw() {
    let mut account = Checking {
        ledger: ledger("Casey", 500),
        free: 2,
        withdrawals: 0,
    };
    if let Err(error) = account.withdraw(700, "rent") {
        panic!("{error}");
    }
}
