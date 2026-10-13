use std::error::Error;
use std::fmt;

#[derive(Debug, Clone)]
enum Transaction {
    Deposit { cents: i64, note: String },
    Withdrawal { cents: i64, note: String },
    Interest { cents: i64, rate: f64 },
    Fee { cents: i64, reason: String },
}

impl Transaction {
    fn signed_cents(&self) -> i64 {
        match self {
            Self::Deposit { cents, .. } | Self::Interest { cents, .. } => *cents,
            Self::Withdrawal { cents, .. } | Self::Fee { cents, .. } => -*cents,
        }
    }

    fn label(&self) -> &str {
        match self {
            Self::Deposit { note, .. } | Self::Withdrawal { note, .. } => note,
            Self::Interest { .. } => "interest",
            Self::Fee { reason, .. } => reason,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum BankError {
    InvalidAmount(i64),
    InsufficientFunds { available: i64, requested: i64 },
    BalanceOverflow,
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
            Self::BalanceOverflow => write!(formatter, "balance arithmetic overflow"),
        }
    }
}

impl Error for BankError {}

#[derive(Debug)]
struct Ledger {
    owner: String,
    balance_cents: i64,
    transactions: Vec<Transaction>,
}

impl Ledger {
    fn new(owner: &str, opening_cents: i64) -> Result<Self, BankError> {
        if opening_cents < 0 {
            return Err(BankError::InvalidAmount(opening_cents));
        }
        Ok(Self {
            owner: owner.to_owned(),
            balance_cents: opening_cents,
            transactions: vec![Transaction::Deposit {
                cents: opening_cents,
                note: "opening balance".to_owned(),
            }],
        })
    }

    fn credit(&mut self, cents: i64, transaction: Transaction) -> Result<(), BankError> {
        if cents <= 0 {
            return Err(BankError::InvalidAmount(cents));
        }
        self.balance_cents = self
            .balance_cents
            .checked_add(cents)
            .ok_or(BankError::BalanceOverflow)?;
        self.transactions.push(transaction);
        Ok(())
    }

    fn debit(&mut self, cents: i64, transaction: Transaction) -> Result<(), BankError> {
        if cents <= 0 {
            return Err(BankError::InvalidAmount(cents));
        }
        let new_balance = self
            .balance_cents
            .checked_sub(cents)
            .ok_or(BankError::BalanceOverflow)?;
        if new_balance < 0 {
            return Err(BankError::InsufficientFunds {
                available: self.balance_cents,
                requested: cents,
            });
        }
        self.balance_cents = new_balance;
        self.transactions.push(transaction);
        Ok(())
    }
}

trait Account {
    fn ledger(&self) -> &Ledger;
    fn ledger_mut(&mut self) -> &mut Ledger;
    fn account_type(&self) -> &str;

    fn owner(&self) -> &str {
        &self.ledger().owner
    }

    fn balance_cents(&self) -> i64 {
        self.ledger().balance_cents
    }

    fn deposit(&mut self, cents: i64, note: &str) -> Result<(), BankError> {
        self.ledger_mut().credit(
            cents,
            Transaction::Deposit {
                cents,
                note: note.to_owned(),
            },
        )
    }

    fn withdraw(&mut self, cents: i64, note: &str) -> Result<(), BankError> {
        self.ledger_mut().debit(
            cents,
            Transaction::Withdrawal {
                cents,
                note: note.to_owned(),
            },
        )
    }

    fn transaction_total(&self) -> i64 {
        self.ledger()
            .transactions
            .iter()
            .filter(|transaction| transaction.signed_cents() != 0)
            .map(Transaction::signed_cents)
            .sum()
    }

    fn summary(&self) -> String {
        format!(
            "{} {}: {}",
            self.account_type(),
            self.owner(),
            money(self.balance_cents())
        )
    }
}

#[derive(Debug)]
struct CheckingAccount {
    ledger: Ledger,
    free_withdrawals: usize,
    withdrawals: usize,
}

impl CheckingAccount {
    fn new(owner: &str, opening_cents: i64, free_withdrawals: usize) -> Result<Self, BankError> {
        Ok(Self {
            ledger: Ledger::new(owner, opening_cents)?,
            free_withdrawals,
            withdrawals: 0,
        })
    }

    fn purchase(&mut self, cents: i64, merchant: &str) -> Result<(), BankError> {
        self.withdraw(cents, merchant)?;
        self.withdrawals += 1;
        if self.withdrawals > self.free_withdrawals {
            self.ledger.debit(
                75,
                Transaction::Fee {
                    cents: 75,
                    reason: "transaction fee".to_owned(),
                },
            )?;
        }
        Ok(())
    }
}

impl Account for CheckingAccount {
    fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    fn ledger_mut(&mut self) -> &mut Ledger {
        &mut self.ledger
    }

    fn account_type(&self) -> &str {
        "checking"
    }
}

#[derive(Debug)]
struct SavingsAccount {
    ledger: Ledger,
    annual_rate: f64,
}

impl SavingsAccount {
    fn new(owner: &str, opening_cents: i64, annual_rate: f64) -> Result<Self, BankError> {
        Ok(Self {
            ledger: Ledger::new(owner, opening_cents)?,
            annual_rate,
        })
    }

    fn apply_monthly_interest(&mut self) -> Result<i64, BankError> {
        let interest =
            ((self.ledger.balance_cents as f64) * self.annual_rate / 12.0).round() as i64;
        if interest > 0 {
            self.ledger.credit(
                interest,
                Transaction::Interest {
                    cents: interest,
                    rate: self.annual_rate,
                },
            )?;
        }
        Ok(interest)
    }
}

impl Account for SavingsAccount {
    fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    fn ledger_mut(&mut self) -> &mut Ledger {
        &mut self.ledger
    }

    fn account_type(&self) -> &str {
        "savings"
    }
}

type AccountPredicate = dyn Fn(&dyn Account) -> bool;

struct AccountRule {
    name: String,
    check: Box<AccountPredicate>,
}

impl AccountRule {
    fn evaluate(&self, account: &dyn Account) -> bool {
        (self.check)(account)
    }
}

fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let absolute = cents.unsigned_abs();
    format!("{sign}${}.{:02}", absolute / 100, absolute % 100)
}

pub fn main() {
    let mut checking = CheckingAccount::new("Avery", 25_000, 1).unwrap();
    checking.deposit(2_500, "paycheck").unwrap();
    checking.purchase(3_499, "grocer").unwrap();
    checking.purchase(850, "bookshop").unwrap();
    println!("declined {:?}", checking.purchase(99_999, "spaceship"));

    let mut savings = SavingsAccount::new("Blair", 100_000, 0.048).unwrap();
    savings.deposit(10_000, "transfer").unwrap();
    let interest = savings.apply_monthly_interest().unwrap();
    println!("interest {}", money(interest));

    let accounts: Vec<Box<dyn Account>> = vec![Box::new(checking), Box::new(savings)];
    let rules = [
        AccountRule {
            name: "positive".to_owned(),
            check: Box::new(|account| account.balance_cents() > 0),
        },
        AccountRule {
            name: "six-month cushion".to_owned(),
            check: Box::new(|account| account.balance_cents() >= 50_000),
        },
    ];

    for account in &accounts {
        println!("{}", account.summary());
        println!("transaction total {}", money(account.transaction_total()));
        let results: Vec<(&str, bool)> = rules
            .iter()
            .map(|rule| (rule.name.as_str(), rule.evaluate(account.as_ref())))
            .collect();
        println!("rules {results:?}");
        for transaction in &account.ledger().transactions {
            match transaction {
                Transaction::Interest { rate, .. } => {
                    println!(
                        "  {} {} rate={rate:.3}",
                        transaction.label(),
                        money(transaction.signed_cents())
                    );
                }
                _ => println!(
                    "  {} {}",
                    transaction.label(),
                    money(transaction.signed_cents())
                ),
            }
        }
    }
    let bank_total: i64 = accounts
        .iter()
        .filter(|account| account.balance_cents() > 0)
        .map(|account| account.balance_cents())
        .sum();
    println!("bank total {}", money(bank_total));
}

pub fn panic_case_overdraw() {
    let mut account = CheckingAccount::new("Casey", 500, 2).unwrap();
    let error = account.withdraw(700, "rent").unwrap_err();
    panic!("{error}");
}
