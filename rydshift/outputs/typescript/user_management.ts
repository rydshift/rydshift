export interface UserAccount {
	userId: number;
	userName: string;
	emailAddress: string;
	firstName: string;
	lastName: string;
	phoneNumber: string | null;
	dateOfBirth: string | null;
	isActive: boolean;
	accountType: AccountType;
	createdAt: string;
	lastLogin: string | null;
	profilePictureUrl: string | null;
}
export interface UserPreferences {
	notificationSettings: NotificationSettings;
	themePreference: ThemeType;
	languageCode: string;
	timeZone: string;
	privacyLevel: PrivacyLevel;
}
export interface NotificationSettings {
	emailNotifications: boolean;
	pushNotifications: boolean;
	smsNotifications: boolean;
	weeklyDigest: boolean;
	marketingEmails: boolean;
}
export type AccountType =
	| "FreeUser"
	| "AdminUser"
	| "PremiumUser"
	| "GuestUser";
export type ThemeType = "SystemDefault" | "DarkMode" | "LightMode";
export type PrivacyLevel = "FriendsOnly" | "PrivateProfile" | "PublicProfile";
export type UserAction =
	| {
			readonly tag: "ChangePassword";
			user_id: number;
			old_password: string;
			new_password: string;
	  }
	| {
			readonly tag: "LoginAttempt";
			email_address: string;
			password_hash: string;
	  }
	| {
			readonly tag: "CreateAccount";
			user_data: UserAccount;
	  }
	| {
			readonly tag: "UpdateProfile";
			user_id: number;
			new_data: UserAccount;
	  }
	| {
			readonly tag: "DeactivateAccount";
			user_id: number;
			reason: string;
	  };
export namespace UserAccount {
	export function create_new_user(
		userName: string,
		emailAddress: string,
		firstName: string,
		lastName: string,
	): UserAccount {
		return {
			userId: 0,
			userName: userName,
			emailAddress: emailAddress,
			firstName: firstName,
			lastName: lastName,
			phoneNumber: null,
			dateOfBirth: null,
			isActive: true,
			accountType: "FreeUser",
			createdAt: "2024-01-01",
			lastLogin: null,
			profilePictureUrl: null,
		} as UserAccount;
	}
	export function get_full_name(self: UserAccount): string {
		return `${self.firstName} ${self.lastName}`;
	}
	export function update_email_address(
		self: UserAccount,
		newEmail: string,
	):
		| {
				readonly ok: true;
				value: [];
		  }
		| {
				readonly ok: false;
				error: string;
		  } {
		return UserAccount.validate_email_format(self, newEmail)
			? (() => {
					self.emailAddress = newEmail;
					return {
						ok: true,
						value: [],
					} as const;
				})()
			: ({
					ok: false,
					error: "Invalid email format",
				} as const);
	}
	export function set_phone_number(
		self: UserAccount,
		phoneNumber: string,
	): undefined {
		self.phoneNumber = phoneNumber;
	}
	export function update_profile_picture(
		self: UserAccount,
		pictureUrl: string,
	): undefined {
		self.profilePictureUrl = pictureUrl;
	}
	export function upgrade_to_premium(self: UserAccount): undefined {
		self.accountType = "PremiumUser";
	}
	export function deactivate_account(self: UserAccount): undefined {
		self.isActive = false;
		self.lastLogin = null;
	}
	export function record_login_attempt(
		self: UserAccount,
		loginTime: string,
	): undefined {
		self.lastLogin = loginTime;
	}
	export function get_account_status(self: UserAccount): string {
		return (() => {
			switch (self.accountType) {
				case "FreeUser": {
					return "Free User";
				}
				case "PremiumUser": {
					return "Premium User";
				}
				case "AdminUser": {
					return "Administrator";
				}
				case "GuestUser": {
					return "Guest";
				}
			}
		})();
	}
	export function validate_email_format(
		self: UserAccount,
		email: string,
	): boolean {
		return email.includes("@") && email.includes(".");
	}
}
export namespace UserPreferences {
	export function create_default_preferences(): UserPreferences {
		return {
			notificationSettings: undefined,
			themePreference: "SystemDefault",
			languageCode: "en",
			timeZone: "UTC",
			privacyLevel: "FriendsOnly",
		} as UserPreferences;
	}
	export function update_theme_preference(
		self: UserPreferences,
		newTheme: ThemeType,
	): undefined {
		self.themePreference = newTheme;
	}
	export function change_language_setting(
		self: UserPreferences,
		languageCode: string,
	): undefined {
		self.languageCode = languageCode;
	}
	export function set_privacy_level(
		self: UserPreferences,
		privacyLevel: PrivacyLevel,
	): undefined {
		self.privacyLevel = privacyLevel;
	}
}
export namespace NotificationSettings {
	export function create_default(): NotificationSettings {
		return {
			emailNotifications: true,
			pushNotifications: true,
			smsNotifications: false,
			weeklyDigest: true,
			marketingEmails: false,
		} as NotificationSettings;
	}
	export function enable_all_notifications(
		self: NotificationSettings,
	): undefined {
		self.emailNotifications = true;
		self.pushNotifications = true;
		self.smsNotifications = true;
		self.weeklyDigest = true;
		self.marketingEmails = true;
	}
	export function disable_marketing_communications(
		self: NotificationSettings,
	): undefined {
		self.marketingEmails = false;
		self.weeklyDigest = false;
	}
}
export function processUserRegistration(
	userName: string,
	emailAddress: string,
	firstName: string,
	lastName: string,
):
	| {
			readonly ok: true;
			value: UserAccount;
	  }
	| {
			readonly ok: false;
			error: string;
	  } {
	const newUser = UserAccount.create_new_user(
		userName,
		emailAddress,
		firstName,
		lastName,
	);
	return UserAccount.validate_email_format(newUser, newUser.emailAddress)
		? ({
				ok: true,
				value: newUser,
			} as const)
		: ({
				ok: false,
				error: "Registration failed: Invalid email address",
			} as const);
}
export function generateUserSummary(
	userAccount: UserAccount,
	userPreferences: UserPreferences,
): string {
	const fullName = UserAccount.get_full_name(userAccount);
	const accountStatus = UserAccount.get_account_status(userAccount);
	const themeName = (() => {
		switch (userPreferences.themePreference) {
			case "LightMode": {
				return "Light";
			}
			case "DarkMode": {
				return "Dark";
			}
			case "SystemDefault": {
				return "System Default";
			}
		}
	})();
	return `User: ${fullName} | Status: ${accountStatus} | Theme: ${themeName} | Language: ${userPreferences.languageCode}`;
}
