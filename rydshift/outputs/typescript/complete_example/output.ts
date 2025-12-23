import { Option, Result, match } from "@mirror/typescript";
export namespace completeExample {
	export function calculateUserScore(
		basePoints: number,
		bonusMultiplier: number,
		timeFactor: number,
	): number {
		const calculatedBonus = basePoints * bonusMultiplier * timeFactor;
		return basePoints + calculatedBonus;
	}
	export function validateEmailAddress(
		emailInput: string,
		requireDomain: boolean,
	): boolean {
		const hasAtSymbol = emailInput.includes("@");
		const hasDotCom = emailInput.includes(".com");
		return requireDomain ? hasAtSymbol && hasDotCom : hasAtSymbol;
	}
	export function processPaymentRequest(
		paymentAmount: number,
		currencyCode: string,
		userAccountId: number,
	): PaymentResult {
		const processingFee = calculateProcessingFee(paymentAmount);
		const totalAmount = paymentAmount + processingFee;
		return {
			transactionId: generateTransactionId(),
			originalAmount: paymentAmount,
			processingFee: processingFee,
			totalAmount: totalAmount,
			currencyCode: currencyCode,
			userAccountId: userAccountId,
			isSuccessful: true,
			errorMessage: null,
		} as PaymentResult;
	}
	export interface UserAccount {
		userId: number;
		userName: string;
		emailAddress: string;
		firstName: string;
		lastName: string;
		dateOfBirth: string | null;
		phoneNumber: string | null;
		profilePictureUrl: string | null;
		accountType: AccountType;
		subscriptionStatus: SubscriptionStatus;
		createdAt: string;
		lastLoginTime: string | null;
		accountBalance: number;
		loyaltyPoints: number;
		isEmailVerified: boolean;
		isPhoneVerified: boolean;
		notificationPreferences: NotificationPreferences;
	}
	export interface NotificationPreferences {
		emailNotifications: boolean;
		pushNotifications: boolean;
		smsNotifications: boolean;
		marketingEmails: boolean;
		weeklyDigest: boolean;
		securityAlerts: boolean;
	}
	export interface PaymentResult {
		transactionId: string;
		originalAmount: number;
		processingFee: number;
		totalAmount: number;
		currencyCode: string;
		userAccountId: number;
		isSuccessful: boolean;
		errorMessage: string | null;
	}
	export type AccountType =
		| "BasicUser"
		| "BusinessUser"
		| "AdminUser"
		| "PremiumUser";
	export type SubscriptionStatus =
		| "ActiveSubscription"
		| "ExpiredSubscription"
		| "CancelledSubscription"
		| "PendingPayment";
	export type PaymentMethod =
		| {
				readonly tag: "DigitalWallet";
				wallet_type: string;
				wallet_id: string;
		  }
		| {
				readonly tag: "BankTransfer";
				account_number: string;
				routing_number: string;
				bank_name: string;
		  }
		| {
				readonly tag: "CreditCard";
				card_number: string;
				expiry_date: string;
				cardholder_name: string;
		  };
	export type NotificationEvent =
		| {
				readonly tag: "PaymentProcessed";
				transaction_id: string;
				payment_amount: number;
		  }
		| {
				readonly tag: "AccountUpgrade";
				user_id: number;
				new_account_type: AccountType;
				upgrade_time: string;
		  }
		| {
				readonly tag: "SecurityAlert";
				user_id: number;
				alert_type: string;
				alert_message: string;
		  }
		| {
				readonly tag: "UserRegistration";
				user_id: number;
				registration_time: string;
		  };
	export namespace UserAccount {
		export function make(
			userName: string,
			emailAddress: string,
			firstName: string,
			lastName: string,
		): UserAccount {
			return {
				userId: generateUserId(),
				userName: userName,
				emailAddress: emailAddress,
				firstName: firstName,
				lastName: lastName,
				dateOfBirth: null,
				phoneNumber: null,
				profilePictureUrl: null,
				accountType: "BasicUser",
				subscriptionStatus: "ActiveSubscription",
				createdAt: getCurrentTimestamp(),
				lastLoginTime: null,
				accountBalance: 0.0,
				loyaltyPoints: 0,
				isEmailVerified: false,
				isPhoneVerified: false,
				notificationPreferences: undefined,
			} as UserAccount;
		}
		export function updatePersonalInformation(
			self: UserAccount,
			newFirstName: string | null,
			newLastName: string | null,
			newPhoneNumber: string | null,
		): undefined {
			if (newFirstName !== null) {
				const firstName = newFirstName;
				self.firstName = firstName;
			}
			if (newLastName !== null) {
				const lastName = newLastName;
				self.lastName = lastName;
			}
			newPhoneNumber !== null
				? (() => {
						const phoneNumber = newPhoneNumber;
						self.phoneNumber = phoneNumber;
					})()
				: undefined;
		}
		export function getFullDisplayName(self: UserAccount): string {
			return `${self.firstName} ${self.lastName} (@${self.userName})`;
		}
		export function calculateLoyaltyRewardPoints(
			self: UserAccount,
			purchaseAmount: number,
		): number {
			const basePoints = purchaseAmount / 10.0;
			const multiplier = (() => {
				switch (self.accountType) {
					case "BasicUser": {
						return 1.0;
					}
					case "PremiumUser": {
						return 1.5;
					}
					case "BusinessUser": {
						return 2.0;
					}
					case "AdminUser": {
						return 3.0;
					}
				}
			})();
			return basePoints * multiplier;
		}
		export function processAccountUpgrade(
			self: UserAccount,
			newAccountType: AccountType,
		): boolean {
			const canUpgrade = (() => {
				const __match = [self.accountType, newAccountType];
				if (__match.length === 2) {
					return true;
				}
				if (__match.length === 2) {
					return true;
				}
				if (__match.length === 2) {
					return true;
				}
				return false;
			})();
			return canUpgrade
				? (() => {
						self.accountType = newAccountType;
						return true;
					})()
				: false;
		}
		export function updateNotificationSettings(
			self: UserAccount,
			newPreferences: NotificationPreferences,
		): undefined {
			self.notificationPreferences = newPreferences;
		}
		export function recordLoginActivity(
			self: UserAccount,
			loginTimestamp: string,
		): undefined {
			self.lastLoginTime = loginTimestamp;
		}
		export function addAccountBalance(
			self: UserAccount,
			amountToAdd: number,
		): number {
			self.accountBalance += amountToAdd;
			return self.accountBalance;
		}
	}
	export namespace NotificationPreferences {
		export function default_(): NotificationPreferences {
			return undefined;
		}
	}
	export namespace NotificationPreferences {
		export function make(): NotificationPreferences {
			return {
				emailNotifications: true,
				pushNotifications: true,
				smsNotifications: false,
				marketingEmails: false,
				weeklyDigest: true,
				securityAlerts: true,
			} as NotificationPreferences;
		}
		export function enableAllNotifications(
			self: NotificationPreferences,
		): undefined {
			self.emailNotifications = true;
			self.pushNotifications = true;
			self.smsNotifications = true;
			self.marketingEmails = true;
			self.weeklyDigest = true;
			self.securityAlerts = true;
		}
		export function disableMarketingCommunications(
			self: NotificationPreferences,
		): undefined {
			self.marketingEmails = false;
			self.weeklyDigest = false;
		}
	}
	export function generateUserId(): number {
		const currentTime = Math.floor(
			(new Date().getTime() - new Date(0).getTime()) / 1000,
		);
		return currentTime % 1000000;
	}
	export function generateTransactionId(): string {
		return `TXN_${generateUserId()}`;
	}
	export function getCurrentTimestamp(): string {
		return "2024-01-01T00:00:00Z";
	}
	export function calculateProcessingFee(paymentAmount: number): number {
		const feePercentage = 0.029;
		const fixedFee = 0.3;
		return paymentAmount * feePercentage + fixedFee;
	}
	export function sendNotificationEmail(
		recipientEmail: string,
		emailSubject: string,
		emailBody: string,
	): boolean {
		const isValidEmail = validateEmailAddress(
			structuredClone(recipientEmail),
			true,
		);
		return isValidEmail
			? (() => {
					(() => {
						console.log(`Sending email to: ${recipientEmail}`);
					})();
					(() => {
						console.log(`Subject: ${emailSubject}`);
					})();
					(() => {
						console.log(`Body: ${emailBody}`);
					})();
					return true;
				})()
			: false;
	}
	export function processUserRegistrationWorkflow(
		registrationData: UserRegistrationData,
	):
		| {
				readonly ok: true;
				value: UserAccount;
		  }
		| {
				readonly ok: false;
				error: string;
		  } {
		const userName = registrationData.preferredUsername;
		const emailAddress = registrationData.emailAddress;
		const firstName = registrationData.firstName;
		const lastName = registrationData.lastName;
		if (!validateEmailAddress(structuredClone(emailAddress), true)) {
			return {
				ok: false,
				error: "Invalid email address format",
			} as const;
		}
		if (userName.length < 3) {
			return {
				ok: false,
				error: "Username too short",
			} as const;
		}
		let newAccount = UserAccount.make(
			userName,
			structuredClone(emailAddress),
			firstName,
			lastName,
		);
		if (registrationData.phoneNumber !== null) {
			const phoneNumber = registrationData.phoneNumber;
			newAccount.phoneNumber = phoneNumber;
		}
		if (registrationData.dateOfBirth !== null) {
			const dateOfBirth = registrationData.dateOfBirth;
			newAccount.dateOfBirth = dateOfBirth;
		}
		const welcomeSubject = `Welcome to our platform, ${newAccount.firstName}!`;
		const welcomeMessage = `Hello ${UserAccount.get_full_display_name(newAccount)}, thank you for joining us! Your account has been created successfully.`;
		const emailSent = sendNotificationEmail(
			emailAddress,
			welcomeSubject,
			welcomeMessage,
		);
		return emailSent
			? ({
					ok: true,
					value: newAccount,
				} as const)
			: ({
					ok: false,
					error: "Failed to send welcome email",
				} as const);
	}
	export interface UserRegistrationData {
		preferredUsername: string;
		emailAddress: string;
		firstName: string;
		lastName: string;
		phoneNumber: string | null;
		dateOfBirth: string | null;
		marketingOptIn: boolean;
	}
	export function main(): undefined {
		const registrationInfo = {
			preferredUsername: "john_doe_2024",
			emailAddress: "john.doe@example.com",
			firstName: "John",
			lastName: "Doe",
			phoneNumber: "+1-555-123-4567",
			dateOfBirth: "1990-01-01",
			marketingOptIn: false,
		} as UserRegistrationData;
		match(processUserRegistrationWorkflow(registrationInfo), {
			Ok: ({ 0: user_account }) =>
				(() => {
					(() => {
						console.log("Account created successfully!");
					})();
					(() => {
						console.log(
							`User: ${UserAccount.get_full_display_name(userAccount)}`,
						);
					})();
					const purchaseAmount = 199.99;
					const loyaltyPoints = UserAccount.calculate_loyalty_reward_points(
						userAccount,
						purchaseAmount,
					);
					(() => {
						console.log(`Earned ${loyaltyPoints} loyalty points`);
					})();
					const newBalance = UserAccount.add_account_balance(
						userAccount,
						purchaseAmount,
					);
					(() => {
						console.log(`New account balance: $${newBalance}`);
					})();
					const paymentResult = processPaymentRequest(
						purchaseAmount,
						"USD",
						userAccount.userId,
					);
					if (paymentResult.isSuccessful) {
						(() => {
							console.log("Payment processed successfully!");
						})();
						(() => {
							console.log(`Transaction ID: ${paymentResult.transactionId}`);
						})();
						(() => {
							console.log(`Total amount: $${paymentResult.totalAmount}`);
						})();
					}
					let newPreferences = NotificationPreferences.make();
					NotificationPreferences.disable_marketing_communications(
						newPreferences,
					);
					UserAccount.update_notification_settings(userAccount, newPreferences);
					UserAccount.record_login_activity(
						userAccount,
						"2024-01-01T12:00:00Z",
					);
					(() => {
						console.log("User setup completed successfully!");
					})();
				})(),
			Err: ({ 0: error_message }) =>
				(() => {
					(() => {
						console.log(`Registration failed: ${errorMessage}`);
					})();
				})(),
		});
	}
}
