import { Option, Result, Vec } from "@mirror/typescript";
export namespace comprehensiveSnakeCase {
	export function calculateTotalPrice(
		basePrice: number,
		taxRate: number,
	): number {
		return basePrice + basePrice * taxRate;
	}
	export interface UserProfile {
		firstName: string;
		lastName: string;
		emailAddress: string | null;
		phoneNumber: string | null;
		isActive: boolean;
		accountBalance: number;
	}
	export interface DatabaseConnection {
		connectionString: string;
		maxPoolSize: number;
		connectionTimeout: number;
	}
	export namespace UserProfile {
		export function make(firstName: string, lastName: string): UserProfile {
			return {
				firstName: firstName,
				lastName: lastName,
				emailAddress: null,
				phoneNumber: null,
				isActive: true,
				accountBalance: 0.0,
			} as UserProfile;
		}
		export function updateEmailAddress(
			self: UserProfile,
			newEmail: string,
		): undefined {
			self.emailAddress = newEmail;
		}
		export function addAccountBalance(
			self: UserProfile,
			amountToAdd: number,
		): undefined {
			self.accountBalance += amountToAdd;
		}
		export function getFullName(self: UserProfile): string {
			return `${self.firstName} ${self.lastName}`;
		}
		export function calculateLoyaltyPoints(
			self: UserProfile,
			purchaseAmount: number,
		): number {
			const basePoints = purchaseAmount / 10.0;
			return self.isActive ? basePoints * 2 : basePoints;
		}
	}
	export namespace DatabaseConnection {
		export function establishConnection(connectionString: string):
			| {
					readonly ok: true;
					value: DatabaseConnection;
			  }
			| {
					readonly ok: false;
					error: string;
			  } {
			const defaultPoolSize = 10;
			const defaultTimeout = 30;
			return {
				ok: true,
				value: {
					connectionString: connectionString,
					maxPoolSize: defaultPoolSize,
					connectionTimeout: defaultTimeout,
				} as DatabaseConnection,
			} as const;
		}
		export function updatePoolSettings(
			self: DatabaseConnection,
			newPoolSize: number,
			newTimeout: number,
		): undefined {
			self.maxPoolSize = newPoolSize;
			self.connectionTimeout = newTimeout;
		}
	}
	export function processUserData(userList: Vec<UserProfile>): Vec<string> {
		let processedNames = Vec.new<string>();
		(() => {
			for (const currentUser of userList) {
				const fullName = UserProfile.get_full_name(currentUser);
				const loyaltyPoints = UserProfile.calculate_loyalty_points(
					currentUser,
					100.0,
				);
				const userSummary = `${fullName} - Points: ${loyaltyPoints}`;
				processedNames.push(userSummary);
			}
		})();
		return processedNames;
	}
	export function main(): undefined {
		let testUser = UserProfile.make("john_doe", "smith_jones");
		UserProfile.update_email_address(testUser, "john.doe@example.com");
		UserProfile.add_account_balance(testUser, 250.75);
		const calculatedTotal = calculateTotalPrice(100.0, 0.08);
		const userPoints = UserProfile.calculate_loyalty_points(
			testUser,
			calculatedTotal,
		);
		(() => {
			console.log(`User: ${UserProfile.get_full_name(testUser)}`);
		})();
		(() => {
			console.log(`Balance: $${testUser.accountBalance}`);
		})();
		(() => {
			console.log(`Loyalty Points: ${userPoints}`);
		})();
	}
}
