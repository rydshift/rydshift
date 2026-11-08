//! Covers: fixtures::template_literal_issues.
//! An account formatted from snake_case fields: names, numbers with precision, a percentage, a
//! conditional inside the arguments, and methods called inside them.

struct Account {
    user_name: String,
    user_id: u32,
    email_address: String,
    is_active: bool,
    account_balance: f64,
}

impl Account {
    fn new(user_name: String, user_id: u32, email_address: String) -> Self {
        Account {
            user_name,
            user_id,
            email_address,
            is_active: true,
            account_balance: 0.0,
        }
    }

    fn display_name(&self) -> String {
        format!("User: {}", self.user_name)
    }

    fn is_premium(&self) -> bool {
        self.account_balance > 100.0
    }
}

fn accounts() {
    let mut account = Account::new("john_doe".to_owned(), 12345, "john@example.com".to_owned());
    account.account_balance = 250.75;
    println!(
        "User: {} (ID: {}) {} {}",
        account.user_name, account.user_id, account.email_address, account.is_active
    );
    println!(
        "Balance: ${:.2} {} {}",
        account.account_balance,
        account.display_name(),
        account.is_premium()
    );
    println!(
        "Summary: {} ({}) has ${:.2} and is {}",
        account.display_name(),
        account.user_id,
        account.account_balance,
        if account.is_premium() {
            "premium"
        } else {
            "standard"
        }
    );
    let (base_price, tax_rate) = (99.99, 0.08);
    println!(
        "Tax {:.1}% final ${:.2}",
        tax_rate * 100.0,
        base_price * (1.0 + tax_rate)
    );
}

pub fn main() {
    accounts();
}
