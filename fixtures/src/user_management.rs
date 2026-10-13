pub struct UserAccount {
    pub user_id: u32,
    pub user_name: String,
    pub email_address: String,
    pub first_name: String,
    pub last_name: String,
    pub phone_number: Option<String>,
    pub date_of_birth: Option<String>,
    pub is_active: bool,
    pub account_type: AccountType,
    pub created_at: String,
    pub last_login: Option<String>,
    pub profile_picture_url: Option<String>,
}

pub struct UserPreferences {
    pub notification_settings: NotificationSettings,
    pub theme_preference: ThemeType,
    pub language_code: String,
    pub time_zone: String,
    pub privacy_level: PrivacyLevel,
}

pub struct NotificationSettings {
    pub email_notifications: bool,
    pub push_notifications: bool,
    pub sms_notifications: bool,
    pub weekly_digest: bool,
    pub marketing_emails: bool,
}

pub enum AccountType {
    FreeUser,
    PremiumUser,
    AdminUser,
    GuestUser,
}

pub enum ThemeType {
    LightMode,
    DarkMode,
    SystemDefault,
}

pub enum PrivacyLevel {
    PublicProfile,
    FriendsOnly,
    PrivateProfile,
}

pub enum UserAction {
    CreateAccount {
        user_data: UserAccount,
    },
    UpdateProfile {
        user_id: u32,
        new_data: UserAccount,
    },
    ChangePassword {
        user_id: u32,
        old_password: String,
        new_password: String,
    },
    DeactivateAccount {
        user_id: u32,
        reason: String,
    },
    LoginAttempt {
        email_address: String,
        password_hash: String,
    },
}

impl UserAccount {
    pub fn create_new_user(
        user_name: String,
        email_address: String,
        first_name: String,
        last_name: String,
    ) -> Self {
        UserAccount {
            user_id: 0,
            user_name,
            email_address,
            first_name,
            last_name,
            phone_number: None,
            date_of_birth: None,
            is_active: true,
            account_type: AccountType::FreeUser,
            created_at: "2024-01-01".to_string(),
            last_login: None,
            profile_picture_url: None,
        }
    }

    pub fn get_full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    pub fn update_email_address(&mut self, new_email: String) -> Result<(), String> {
        if self.validate_email_format(&new_email) {
            self.email_address = new_email;
            Ok(())
        } else {
            Err("Invalid email format".to_string())
        }
    }

    pub fn set_phone_number(&mut self, phone_number: String) {
        self.phone_number = Some(phone_number);
    }

    pub fn update_profile_picture(&mut self, picture_url: String) {
        self.profile_picture_url = Some(picture_url);
    }

    pub fn upgrade_to_premium(&mut self) {
        self.account_type = AccountType::PremiumUser;
    }

    pub fn deactivate_account(&mut self) {
        self.is_active = false;
        self.last_login = None;
    }

    pub fn record_login_attempt(&mut self, login_time: String) {
        self.last_login = Some(login_time);
    }

    pub fn get_account_status(&self) -> String {
        match self.account_type {
            AccountType::FreeUser => "Free User".to_string(),
            AccountType::PremiumUser => "Premium User".to_string(),
            AccountType::AdminUser => "Administrator".to_string(),
            AccountType::GuestUser => "Guest".to_string(),
        }
    }

    fn validate_email_format(&self, email: &str) -> bool {
        email.contains('@') && email.contains('.')
    }
}

impl UserPreferences {
    pub fn create_default_preferences() -> Self {
        UserPreferences {
            notification_settings: NotificationSettings::create_default(),
            theme_preference: ThemeType::SystemDefault,
            language_code: "en".to_string(),
            time_zone: "UTC".to_string(),
            privacy_level: PrivacyLevel::FriendsOnly,
        }
    }

    pub fn update_theme_preference(&mut self, new_theme: ThemeType) {
        self.theme_preference = new_theme;
    }

    pub fn change_language_setting(&mut self, language_code: String) {
        self.language_code = language_code;
    }

    pub fn set_privacy_level(&mut self, privacy_level: PrivacyLevel) {
        self.privacy_level = privacy_level;
    }
}

impl NotificationSettings {
    pub fn create_default() -> Self {
        NotificationSettings {
            email_notifications: true,
            push_notifications: true,
            sms_notifications: false,
            weekly_digest: true,
            marketing_emails: false,
        }
    }

    pub fn enable_all_notifications(&mut self) {
        self.email_notifications = true;
        self.push_notifications = true;
        self.sms_notifications = true;
        self.weekly_digest = true;
        self.marketing_emails = true;
    }

    pub fn disable_marketing_communications(&mut self) {
        self.marketing_emails = false;
        self.weekly_digest = false;
    }
}

pub fn process_user_registration(
    user_name: String,
    email_address: String,
    first_name: String,
    last_name: String,
) -> Result<UserAccount, String> {
    let new_user = UserAccount::create_new_user(user_name, email_address, first_name, last_name);

    if new_user.validate_email_format(&new_user.email_address) {
        Ok(new_user)
    } else {
        Err("Registration failed: Invalid email address".to_string())
    }
}

pub fn generate_user_summary(
    user_account: &UserAccount,
    user_preferences: &UserPreferences,
) -> String {
    let full_name = user_account.get_full_name();
    let account_status = user_account.get_account_status();
    let theme_name = match user_preferences.theme_preference {
        ThemeType::LightMode => "Light",
        ThemeType::DarkMode => "Dark",
        ThemeType::SystemDefault => "System Default",
    };

    format!(
        "User: {} | Status: {} | Theme: {} | Language: {}",
        full_name, account_status, theme_name, user_preferences.language_code
    )
}

pub fn main() {
    let invalid = process_user_registration(
        "bad".to_string(),
        "invalid".to_string(),
        "Bad".to_string(),
        "Email".to_string(),
    );
    println!(
        "process_user_registration(invalid).is_err() = {:?}",
        invalid.is_err()
    );

    let mut user = process_user_registration(
        "ada".to_string(),
        "ada@example.com".to_string(),
        "Ada".to_string(),
        "Lovelace".to_string(),
    )
    .unwrap();
    println!("user.get_full_name() = {:?}", user.get_full_name());
    println!(
        "user.update_email_address(valid) = {:?}",
        user.update_email_address("ada@math.org".to_string())
    );
    println!(
        "user.update_email_address(invalid) = {:?}",
        user.update_email_address("invalid".to_string())
    );
    user.set_phone_number("555-0100".to_string());
    user.update_profile_picture("avatar.png".to_string());
    user.record_login_attempt("2024-01-02".to_string());
    println!(
        "user.get_account_status(free) = {:?}",
        user.get_account_status()
    );
    user.upgrade_to_premium();
    println!(
        "user.get_account_status(premium) = {:?}",
        user.get_account_status()
    );
    user.deactivate_account();
    println!("user.is_active = {:?}", user.is_active);

    let mut preferences = UserPreferences::create_default_preferences();
    preferences.notification_settings.enable_all_notifications();
    preferences
        .notification_settings
        .disable_marketing_communications();
    preferences.update_theme_preference(ThemeType::DarkMode);
    preferences.change_language_setting("pl".to_string());
    preferences.set_privacy_level(PrivacyLevel::PrivateProfile);
    println!(
        "generate_user_summary(...) = {:?}",
        generate_user_summary(&user, &preferences)
    );

    for account_type in [
        AccountType::FreeUser,
        AccountType::PremiumUser,
        AccountType::AdminUser,
        AccountType::GuestUser,
    ] {
        user.account_type = account_type;
        println!(
            "user.get_account_status() = {:?}",
            user.get_account_status()
        );
    }
    for theme in [
        ThemeType::LightMode,
        ThemeType::DarkMode,
        ThemeType::SystemDefault,
    ] {
        preferences.update_theme_preference(theme);
        println!(
            "generate_user_summary(theme) = {:?}",
            generate_user_summary(&user, &preferences)
        );
    }
    for privacy in [
        PrivacyLevel::PublicProfile,
        PrivacyLevel::FriendsOnly,
        PrivacyLevel::PrivateProfile,
    ] {
        preferences.set_privacy_level(privacy);
        println!(
            "preferences.language_code = {:?}",
            preferences.language_code
        );
    }

    let actions = [
        UserAction::CreateAccount {
            user_data: UserAccount::create_new_user(
                "new".to_string(),
                "new@example.com".to_string(),
                "New".to_string(),
                "User".to_string(),
            ),
        },
        UserAction::UpdateProfile {
            user_id: 1,
            new_data: UserAccount::create_new_user(
                "updated".to_string(),
                "updated@example.com".to_string(),
                "Updated".to_string(),
                "User".to_string(),
            ),
        },
        UserAction::ChangePassword {
            user_id: 2,
            old_password: "old".to_string(),
            new_password: "new".to_string(),
        },
        UserAction::DeactivateAccount {
            user_id: 3,
            reason: "requested".to_string(),
        },
        UserAction::LoginAttempt {
            email_address: "ada@example.com".to_string(),
            password_hash: "hash".to_string(),
        },
    ];
    for action in actions {
        let label = match action {
            UserAction::CreateAccount { user_data } => format!("create:{}", user_data.user_name),
            UserAction::UpdateProfile { user_id, new_data } => {
                format!("update:{user_id}:{}", new_data.user_name)
            }
            UserAction::ChangePassword {
                user_id,
                old_password,
                new_password,
            } => format!(
                "password:{user_id}:{}:{}",
                old_password.len(),
                new_password.len()
            ),
            UserAction::DeactivateAccount { user_id, reason } => {
                format!("deactivate:{user_id}:{reason}")
            }
            UserAction::LoginAttempt {
                email_address,
                password_hash,
            } => format!("login:{email_address}:{password_hash}"),
        };
        println!("user_action = {:?}", label);
    }
}
