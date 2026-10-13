// Complete Demo Example - Showcasing All Conversion Features
// This file demonstrates comprehensive snake_case to camelCase conversion
// across all supported Rust constructs

// Basic functions with snake_case names and parameters
pub fn calculate_user_score(base_points: i32, bonus_multiplier: f64, time_factor: f64) -> i32 {
    let calculated_bonus = (base_points as f64 * bonus_multiplier * time_factor) as i32;

    base_points + calculated_bonus
}

pub fn validate_email_address(email_input: String, require_domain: bool) -> bool {
    let has_at_symbol = email_input.contains('@');
    let has_dot_com = email_input.contains(".com");

    if require_domain {
        has_at_symbol && has_dot_com
    } else {
        has_at_symbol
    }
}

pub fn process_payment_request(
    payment_amount: f64,
    currency_code: String,
    user_account_id: u32,
) -> PaymentResult {
    let processing_fee = calculate_processing_fee(payment_amount);
    let total_amount = payment_amount + processing_fee;

    PaymentResult {
        transaction_id: generate_transaction_id(),
        original_amount: payment_amount,
        processing_fee,
        total_amount,
        currency_code,
        user_account_id,
        is_successful: true,
        error_message: None,
    }
}

// Complex struct with nested fields and various types
pub struct UserAccount {
    pub user_id: u32,
    pub user_name: String,
    pub email_address: String,
    pub first_name: String,
    pub last_name: String,
    pub date_of_birth: Option<String>,
    pub phone_number: Option<String>,
    pub profile_picture_url: Option<String>,
    pub account_type: AccountType,
    pub subscription_status: SubscriptionStatus,
    pub created_at: String,
    pub last_login_time: Option<String>,
    pub account_balance: f64,
    pub loyalty_points: i32,
    pub is_email_verified: bool,
    pub is_phone_verified: bool,
    pub notification_preferences: NotificationPreferences,
}

pub struct NotificationPreferences {
    pub email_notifications: bool,
    pub push_notifications: bool,
    pub sms_notifications: bool,
    pub marketing_emails: bool,
    pub weekly_digest: bool,
    pub security_alerts: bool,
}

pub struct PaymentResult {
    pub transaction_id: String,
    pub original_amount: f64,
    pub processing_fee: f64,
    pub total_amount: f64,
    pub currency_code: String,
    pub user_account_id: u32,
    pub is_successful: bool,
    pub error_message: Option<String>,
}

// Enums with various variants
pub enum AccountType {
    BasicUser,
    PremiumUser,
    BusinessUser,
    AdminUser,
}

pub enum SubscriptionStatus {
    ActiveSubscription,
    ExpiredSubscription,
    CancelledSubscription,
    PendingPayment,
}

pub enum PaymentMethod {
    CreditCard {
        card_number: String,
        expiry_date: String,
        cardholder_name: String,
    },
    BankTransfer {
        account_number: String,
        routing_number: String,
        bank_name: String,
    },
    DigitalWallet {
        wallet_type: String,
        wallet_id: String,
    },
}

pub enum NotificationEvent {
    UserRegistration {
        user_id: u32,
        registration_time: String,
    },
    PaymentProcessed {
        transaction_id: String,
        payment_amount: f64,
    },
    AccountUpgrade {
        user_id: u32,
        new_account_type: AccountType,
        upgrade_time: String,
    },
    SecurityAlert {
        user_id: u32,
        alert_type: String,
        alert_message: String,
    },
}

// Implementation blocks with snake_case method names
impl UserAccount {
    pub fn new(
        user_name: String,
        email_address: String,
        first_name: String,
        last_name: String,
    ) -> Self {
        UserAccount {
            user_id: generate_user_id(),
            user_name,
            email_address,
            first_name,
            last_name,
            date_of_birth: None,
            phone_number: None,
            profile_picture_url: None,
            account_type: AccountType::BasicUser,
            subscription_status: SubscriptionStatus::ActiveSubscription,
            created_at: get_current_timestamp(),
            last_login_time: None,
            account_balance: 0.0,
            loyalty_points: 0,
            is_email_verified: false,
            is_phone_verified: false,
            notification_preferences: NotificationPreferences::new(),
        }
    }

    pub fn update_personal_information(
        &mut self,
        new_first_name: Option<String>,
        new_last_name: Option<String>,
        new_phone_number: Option<String>,
    ) {
        if let Some(first_name) = new_first_name {
            self.first_name = first_name;
        }
        if let Some(last_name) = new_last_name {
            self.last_name = last_name;
        }
        if let Some(phone_number) = new_phone_number {
            self.phone_number = Some(phone_number);
        }
    }

    pub fn get_full_display_name(&self) -> String {
        format!(
            "{} {} (@{})",
            self.first_name, self.last_name, self.user_name
        )
    }

    pub fn calculate_loyalty_reward_points(&self, purchase_amount: f64) -> i32 {
        let base_points = (purchase_amount / 10.0) as i32;
        let multiplier = match self.account_type {
            AccountType::BasicUser => 1.0,
            AccountType::PremiumUser => 1.5,
            AccountType::BusinessUser => 2.0,
            AccountType::AdminUser => 3.0,
        };
        (base_points as f64 * multiplier) as i32
    }

    pub fn process_account_upgrade(&mut self, new_account_type: AccountType) -> bool {
        let can_upgrade = match (&self.account_type, &new_account_type) {
            (AccountType::BasicUser, AccountType::PremiumUser) => std::hint::black_box(true),
            (AccountType::BasicUser, AccountType::BusinessUser) => std::hint::black_box(true),
            (AccountType::PremiumUser, AccountType::BusinessUser) => std::hint::black_box(true),
            _ => false,
        };

        if can_upgrade {
            self.account_type = new_account_type;
            true
        } else {
            false
        }
    }

    pub fn update_notification_settings(&mut self, new_preferences: NotificationPreferences) {
        self.notification_preferences = new_preferences;
    }

    pub fn record_login_activity(&mut self, login_timestamp: String) {
        self.last_login_time = Some(login_timestamp);
    }

    pub fn add_account_balance(&mut self, amount_to_add: f64) -> f64 {
        self.account_balance += amount_to_add;
        self.account_balance
    }
}

impl Default for NotificationPreferences {
    fn default() -> Self {
        Self::new()
    }
}

impl NotificationPreferences {
    pub fn new() -> Self {
        NotificationPreferences {
            email_notifications: true,
            push_notifications: true,
            sms_notifications: false,
            marketing_emails: false,
            weekly_digest: true,
            security_alerts: true,
        }
    }

    pub fn enable_all_notifications(&mut self) {
        self.email_notifications = true;
        self.push_notifications = true;
        self.sms_notifications = true;
        self.marketing_emails = true;
        self.weekly_digest = true;
        self.security_alerts = true;
    }

    pub fn disable_marketing_communications(&mut self) {
        self.marketing_emails = false;
        self.weekly_digest = false;
    }
}

// Utility functions demonstrating various conversion patterns
pub fn generate_user_id() -> u32 {
    424242
}

pub fn generate_transaction_id() -> String {
    format!("TXN_{}", generate_user_id())
}

pub fn get_current_timestamp() -> String {
    "2024-01-01T00:00:00Z".to_string()
}

pub fn calculate_processing_fee(payment_amount: f64) -> f64 {
    let fee_percentage = 0.029; // 2.9%
    let fixed_fee = 0.30;
    (payment_amount * fee_percentage) + fixed_fee
}

pub fn send_notification_email(
    recipient_email: String,
    email_subject: String,
    email_body: String,
) -> bool {
    // Simulate email sending
    let is_valid_email = validate_email_address(recipient_email.clone(), true);
    if is_valid_email {
        println!("Sending email to: {}", recipient_email);
        println!("Subject: {}", email_subject);
        println!("Body: {}", email_body);
        true
    } else {
        false
    }
}

// Complex function demonstrating nested operations
pub fn process_user_registration_workflow(
    registration_data: UserRegistrationData,
) -> Result<UserAccount, String> {
    let user_name = registration_data.preferred_username;
    let email_address = registration_data.email_address;
    let first_name = registration_data.first_name;
    let last_name = registration_data.last_name;

    // Validate input data
    if !validate_email_address(email_address.clone(), true) {
        return Err("Invalid email address format".to_string());
    }

    if user_name.len() < 3 {
        return Err("Username too short".to_string());
    }

    // Create new account
    let mut new_account = UserAccount::new(user_name, email_address.clone(), first_name, last_name);

    // Set optional fields
    if let Some(phone_number) = registration_data.phone_number {
        new_account.phone_number = Some(phone_number);
    }

    if let Some(date_of_birth) = registration_data.date_of_birth {
        new_account.date_of_birth = Some(date_of_birth);
    }

    // Send welcome email
    let welcome_subject = format!("Welcome to our platform, {}!", new_account.first_name);
    let welcome_message = format!(
        "Hello {}, thank you for joining us! Your account has been created successfully.",
        new_account.get_full_display_name()
    );

    let email_sent = send_notification_email(email_address, welcome_subject, welcome_message);

    if email_sent {
        Ok(new_account)
    } else {
        Err("Failed to send welcome email".to_string())
    }
}

pub struct UserRegistrationData {
    pub preferred_username: String,
    pub email_address: String,
    pub first_name: String,
    pub last_name: String,
    pub phone_number: Option<String>,
    pub date_of_birth: Option<String>,
    pub marketing_opt_in: bool,
}

// Main function demonstrating usage patterns
pub fn main() {
    println!(
        "calculate_user_score(100, 0.5, 2.0) = {:?}",
        calculate_user_score(100, 0.5, 2.0)
    );
    println!(
        "calculate_user_score(0, 1.0, 1.0) = {:?}",
        calculate_user_score(0, 1.0, 1.0)
    );
    println!(
        "validate_email_address(valid, true) = {:?}",
        validate_email_address("a@example.com".to_string(), true)
    );
    println!(
        "validate_email_address(short, false) = {:?}",
        validate_email_address("a@b".to_string(), false)
    );
    println!(
        "validate_email_address(invalid, true) = {:?}",
        validate_email_address("invalid".to_string(), true)
    );
    println!("generate_user_id() = {:?}", generate_user_id());
    println!(
        "generate_transaction_id() = {:?}",
        generate_transaction_id()
    );
    println!("get_current_timestamp() = {:?}", get_current_timestamp());
    println!(
        "calculate_processing_fee(0.0) = {:?}",
        calculate_processing_fee(0.0)
    );
    println!(
        "calculate_processing_fee(100.0) = {:?}",
        calculate_processing_fee(100.0)
    );
    println!(
        "send_notification_email(invalid) = {:?}",
        send_notification_email(
            "invalid".to_string(),
            "subject".to_string(),
            "body".to_string()
        )
    );
    // Create registration data
    let registration_info = UserRegistrationData {
        preferred_username: "john_doe_2024".to_string(),
        email_address: "john.doe@example.com".to_string(),
        first_name: "John".to_string(),
        last_name: "Doe".to_string(),
        phone_number: Some("+1-555-123-4567".to_string()),
        date_of_birth: Some("1990-01-01".to_string()),
        marketing_opt_in: false,
    };

    // Process registration
    match process_user_registration_workflow(registration_info) {
        Ok(mut user_account) => {
            println!("Account created successfully!");
            println!("User: {}", user_account.get_full_display_name());

            // Demonstrate various operations
            let purchase_amount = 199.99;
            let loyalty_points = user_account.calculate_loyalty_reward_points(purchase_amount);
            println!("Earned {} loyalty points", loyalty_points);

            // Update account balance
            let new_balance = user_account.add_account_balance(purchase_amount);
            println!("New account balance: ${:.2}", new_balance);

            // Process payment
            let payment_result =
                process_payment_request(purchase_amount, "USD".to_string(), user_account.user_id);

            if payment_result.is_successful {
                println!("Payment processed successfully!");
                println!("Transaction ID: {}", payment_result.transaction_id);
                println!("Total amount: ${:.2}", payment_result.total_amount);
            }

            // Update notification preferences
            let mut new_preferences = NotificationPreferences::new();
            new_preferences.disable_marketing_communications();
            user_account.update_notification_settings(new_preferences);

            user_account.update_personal_information(
                Some("Augusta".to_string()),
                None,
                Some("555-0100".to_string()),
            );
            println!(
                "user_account.get_full_display_name() = {:?}",
                user_account.get_full_display_name()
            );
            println!(
                "user_account.process_account_upgrade(premium) = {:?}",
                user_account.process_account_upgrade(AccountType::PremiumUser)
            );
            println!(
                "user_account.process_account_upgrade(admin) = {:?}",
                user_account.process_account_upgrade(AccountType::AdminUser)
            );

            let mut all_preferences = NotificationPreferences::new();
            all_preferences.enable_all_notifications();
            all_preferences.disable_marketing_communications();
            println!(
                "all_preferences.marketing_emails = {:?}",
                all_preferences.marketing_emails
            );

            // Record login
            user_account.record_login_activity("2024-01-01T12:00:00Z".to_string());

            println!("User setup completed successfully!");

            for account_type in [
                AccountType::BasicUser,
                AccountType::PremiumUser,
                AccountType::BusinessUser,
                AccountType::AdminUser,
            ] {
                user_account.account_type = account_type;
                println!(
                    "calculate_loyalty_reward_points(100.0) = {:?}",
                    user_account.calculate_loyalty_reward_points(100.0)
                );
            }
        }
        Err(error_message) => {
            println!("Registration failed: {}", error_message);
        }
    }

    let invalid_registration = UserRegistrationData {
        preferred_username: "ab".to_string(),
        email_address: "invalid".to_string(),
        first_name: "A".to_string(),
        last_name: "B".to_string(),
        phone_number: None,
        date_of_birth: None,
        marketing_opt_in: true,
    };
    println!(
        "process_user_registration_workflow(invalid).is_err() = {:?}",
        process_user_registration_workflow(invalid_registration).is_err()
    );

    let payment_methods = [
        PaymentMethod::CreditCard {
            card_number: "1111".to_string(),
            expiry_date: "12/30".to_string(),
            cardholder_name: "Ada".to_string(),
        },
        PaymentMethod::BankTransfer {
            account_number: "2222".to_string(),
            routing_number: "3333".to_string(),
            bank_name: "Bank".to_string(),
        },
        PaymentMethod::DigitalWallet {
            wallet_type: "Example".to_string(),
            wallet_id: "wallet".to_string(),
        },
    ];
    for method in payment_methods {
        let description = match method {
            PaymentMethod::CreditCard {
                card_number,
                expiry_date,
                cardholder_name,
            } => format!("card:{card_number}:{expiry_date}:{cardholder_name}"),
            PaymentMethod::BankTransfer {
                account_number,
                routing_number,
                bank_name,
            } => format!("bank:{account_number}:{routing_number}:{bank_name}"),
            PaymentMethod::DigitalWallet {
                wallet_type,
                wallet_id,
            } => format!("wallet:{wallet_type}:{wallet_id}"),
        };
        println!("payment_method = {:?}", description);
    }

    for status in [
        SubscriptionStatus::ActiveSubscription,
        SubscriptionStatus::ExpiredSubscription,
        SubscriptionStatus::CancelledSubscription,
        SubscriptionStatus::PendingPayment,
    ] {
        let label = match status {
            SubscriptionStatus::ActiveSubscription => "active",
            SubscriptionStatus::ExpiredSubscription => "expired",
            SubscriptionStatus::CancelledSubscription => "cancelled",
            SubscriptionStatus::PendingPayment => "pending",
        };
        println!("subscription_status = {:?}", label);
    }

    let events = [
        NotificationEvent::UserRegistration {
            user_id: 1,
            registration_time: "now".to_string(),
        },
        NotificationEvent::PaymentProcessed {
            transaction_id: "txn".to_string(),
            payment_amount: 1.0,
        },
        NotificationEvent::AccountUpgrade {
            user_id: 2,
            new_account_type: AccountType::BusinessUser,
            upgrade_time: "later".to_string(),
        },
        NotificationEvent::SecurityAlert {
            user_id: 3,
            alert_type: "login".to_string(),
            alert_message: "new device".to_string(),
        },
    ];
    for event in events {
        let label = match event {
            NotificationEvent::UserRegistration {
                user_id,
                registration_time,
            } => format!("registered:{user_id}:{registration_time}"),
            NotificationEvent::PaymentProcessed {
                transaction_id,
                payment_amount,
            } => format!("payment:{transaction_id}:{payment_amount}"),
            NotificationEvent::AccountUpgrade {
                user_id,
                new_account_type,
                upgrade_time,
            } => {
                let kind = match new_account_type {
                    AccountType::BasicUser => "basic",
                    AccountType::PremiumUser => "premium",
                    AccountType::BusinessUser => "business",
                    AccountType::AdminUser => "admin",
                };
                format!("upgrade:{user_id}:{kind}:{upgrade_time}")
            }
            NotificationEvent::SecurityAlert {
                user_id,
                alert_type,
                alert_message,
            } => format!("security:{user_id}:{alert_type}:{alert_message}"),
        };
        println!("notification_event = {:?}", label);
    }
}
