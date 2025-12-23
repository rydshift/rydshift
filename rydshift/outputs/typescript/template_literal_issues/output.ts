export namespace templateLiteralIssues {
	export interface TestUser {
		userName: string;
		userId: number;
		emailAddress: string;
		isActive: boolean;
		accountBalance: number;
	}
	export namespace TestUser {
		export function make(
			userName: string,
			userId: number,
			emailAddress: string,
		): TestUser {
			return {
				userName: userName,
				userId: userId,
				emailAddress: emailAddress,
				isActive: true,
				accountBalance: 0.0,
			} as TestUser;
		}
		export function getDisplayName(self: TestUser): string {
			return `User: ${self.userName}`;
		}
		export function getUserId(self: TestUser): number {
			return self.userId;
		}
		export function updateBalance(
			self: TestUser,
			newBalance: number,
		): undefined {
			self.accountBalance = newBalance;
		}
		export function isPremiumUser(self: TestUser): boolean {
			return self.accountBalance > 100.0;
		}
	}
	export function testTemplateLiteralIssues(): undefined {
		let testUser = TestUser.make("john_doe", 12345, "john@example.com");
		TestUser.update_balance(testUser, 250.75);
		const userDisplayName = TestUser.get_display_name(testUser);
		const currentUserId = TestUser.get_user_id(testUser);
		const isPremium = TestUser.is_premium_user(testUser);
		(() => {
			console.log(`User Info: ${userDisplayName}`);
		})();
		(() => {
			console.log(`ID: ${currentUserId}`);
		})();
		(() => {
			console.log(`Premium Status: ${isPremium}`);
		})();
		(() => {
			console.log(`User: ${testUser.userName} (ID: ${testUser.userId})`);
		})();
		(() => {
			console.log(`Email: ${testUser.emailAddress}`);
		})();
		(() => {
			console.log(`Active: ${testUser.isActive}`);
		})();
		(() => {
			console.log(`Balance: $${testUser.accountBalance}`);
		})();
		(() => {
			console.log(`Display: ${TestUser.get_display_name(testUser)}`);
		})();
		(() => {
			console.log(`User ID: ${TestUser.get_user_id(testUser)}`);
		})();
		(() => {
			console.log(`Is Premium: ${TestUser.is_premium_user(testUser)}`);
		})();
		(() => {
			console.log(
				`Status: ${testUser.isActive ? "Active" : "Inactive"} - Balance: $${testUser.accountBalance}`,
			);
		})();
		(() => {
			console.log(
				`Summary: ${TestUser.get_display_name(testUser)} (${testUser.userId}) has $${testUser.accountBalance} and is ${TestUser.is_premium_user(testUser) ? "premium" : "standard"}`,
			);
		})();
	}
	export function testConstructorParameters(): undefined {
		const userOne = TestUser.make("alice_smith", 1001, "alice@test.com");
		const userTwo = TestUser.make("bob_jones", 1002, "bob@test.com");
		(() => {
			console.log(`Created users: ${userOne.userName} and ${userTwo.userName}`);
		})();
	}
	export function testFormatStringEdgeCases(): undefined {
		const basePrice = 99.99;
		const taxRate = 0.08;
		const finalPrice = basePrice * (1.0 + taxRate);
		(() => {
			console.log(`Base price: $${basePrice}`);
		})();
		(() => {
			console.log(`Tax rate: ${taxRate * 100.0}%`);
		})();
		(() => {
			console.log(`Final price: $${finalPrice}`);
		})();
		const productName = "Premium Widget";
		const productCode = "PW-001";
		const stockCount = 42;
		(() => {
			console.log(`Product: ${productName} (Code: ${productCode})`);
		})();
		(() => {
			console.log(`Stock: ${stockCount} units available`);
		})();
		(() => {
			console.log(`Price: $${basePrice} per unit`);
		})();
	}
	export function main(): undefined {
		testTemplateLiteralIssues();
		testConstructorParameters();
		testFormatStringEdgeCases();
	}
}
