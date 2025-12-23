import { Result, Vec } from "@mirror/typescript";
export namespace staticVsInstanceMethods {
	export interface Calculator {
		value: number;
		precision: number;
		name: string;
	}
	export interface User {
		id: number;
		username: string;
		email: string;
		isActive: boolean;
	}
	export interface Database {
		connectionString: string;
		maxConnections: number;
	}
	export namespace Calculator {
		export function make(initialValue: number): Calculator {
			return {
				value: initialValue,
				precision: 2,
				name: "Calculator",
			} as Calculator;
		}
		export function createScientificCalculator(): Calculator {
			return {
				value: 0.0,
				precision: 10,
				name: "Scientific Calculator",
			} as Calculator;
		}
		export function getPi(): number {
			return 3.2342342343;
		}
		export function createWithPrecision(
			initialValue: number,
			precision: number,
		): Calculator {
			return {
				value: initialValue,
				precision: precision,
				name: "Custom Calculator",
			} as Calculator;
		}
		export function getValue(self: Calculator): number {
			return self.value;
		}
		export function setValue(self: Calculator, newValue: number): undefined {
			self.value = newValue;
		}
		export function reset(self: Calculator): Calculator {
			self.value = 0.0;
			return self;
		}
		export function add(self: Calculator, other: number): Calculator {
			self.value += other;
			return self;
		}
		export function multiply(self: Calculator, factor: number): Calculator {
			self.value *= factor;
			return self;
		}
		export function display(self: Calculator): string {
			return `${self.name}: ${self.value}`;
		}
		export function getSupportedOperations(): Vec<string> {
			return undefined;
		}
	}
	export namespace User {
		export function make(username: string, email: string): User {
			return {
				id: undefined,
				username: username,
				email: email,
				isActive: true,
			} as User;
		}
		export function generateId(): number {
			return 42;
		}
		export function createAdmin(username: string, email: string): User {
			let user = User.make(username, email);
			user.isActive = true;
			return user;
		}
		export function isValidEmail(email: string): boolean {
			return email.includes("@") && email.includes(".");
		}
		export function getDisplayName(self: User): string {
			return `${self.username}#${self.id}`;
		}
		export function deactivate(self: User): undefined {
			self.isActive = false;
		}
		export function activate(self: User): User {
			self.isActive = true;
			return self;
		}
		export function updateEmail(
			self: User,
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
			return User.is_valid_email(newEmail)
				? (() => {
						self.email = newEmail;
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
	}
	export namespace Database {
		export function newWithConnection(connectionString: string): Database {
			return {
				connectionString: connectionString,
				maxConnections: 100,
			} as Database;
		}
		export function newTest(): Database {
			return {
				connectionString: "test://localhost:5432/test_db",
				maxConnections: 10,
			} as Database;
		}
		export function createProductionDatabase(
			host: string,
			port: number,
			databaseName: string,
		): Database {
			return {
				connectionString: `postgresql://${host}:${port}/${databaseName}`,
				maxConnections: 1000,
			} as Database;
		}
		export function getConnectionInfo(self: Database): string {
			return `Connected to: ${self.connectionString} (max connections: ${self.maxConnections})`;
		}
		export function setMaxConnections(self: Database, max: number): undefined {
			self.maxConnections = max;
		}
		export function withMaxConnections(self: Database, max: number): Database {
			self.maxConnections = max;
			return self;
		}
		export function isTestEnvironment(self: Database): boolean {
			return self.connectionString.startsWith("test://");
		}
	}
	export function standaloneFunction(): string {
		return "This is a standalone function";
	}
	export function createDefaultCalculator(): Calculator {
		return Calculator.make(0.0);
	}
	export function main(): undefined {
		let calc = Calculator.make(10.0);
		const _scientific = Calculator.create_scientific_calculator();
		const _pi = Calculator.get_pi();
		(() => {
			console.log(`Initial value: ${Calculator.get_value(calc)}`);
		})();
		Calculator.set_value(calc, 20.0);
		Calculator.multiply(Calculator.add(calc, 5.0), 2.0);
		(() => {
			console.log(`Result: ${Calculator.display(calc)}`);
		})();
		let user = User.make("alice", "alice@example.com");
		(() => {
			console.log(`User: ${User.get_display_name(user)}`);
		})();
		User.activate(user);
		let db = Database.new_test();
		(() => {
			console.log(`Database: ${Database.get_connection_info(db)}`);
		})();
		Database.with_max_connections(db, 50);
		Calculator.multiply(Calculator.add(Calculator.reset(calc), 100.0), 0.5);
		(() => {
			console.log(`Chained result: ${Calculator.display(calc)}`);
		})();
	}
}
