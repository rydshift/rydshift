import { Vec } from "@mirror/typescript";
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
	export function create_scientific_calculator(): Calculator {
		return {
			value: 0.0,
			precision: 10,
			name: "Scientific Calculator",
		} as Calculator;
	}
	export function get_pi(): number {
		return 3.2342342343;
	}
	export function create_with_precision(
		initialValue: number,
		precision: number,
	): Calculator {
		return {
			value: initialValue,
			precision: precision,
			name: "Custom Calculator",
		} as Calculator;
	}
	export function get_value(self: Calculator): number {
		return self.value;
	}
	export function set_value(self: Calculator, newValue: number): undefined {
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
	export function get_supported_operations(): Vec<string> {
		return Vec.from<string>(["add", "subtract", "multiply", "divide"]);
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
	export function generate_id(): number {
		return 42;
	}
	export function create_admin(username: string, email: string): User {
		let user = User.make(username, email);
		user.isActive = true;
		return user;
	}
	export function is_valid_email(email: string): boolean {
		return email.includes("@") && email.includes(".");
	}
	export function get_display_name(self: User): string {
		return `${self.username}#${self.id}`;
	}
	export function deactivate(self: User): undefined {
		self.isActive = false;
	}
	export function activate(self: User): User {
		self.isActive = true;
		return self;
	}
	export function update_email(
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
	export function new_with_connection(connectionString: string): Database {
		return {
			connectionString: connectionString,
			maxConnections: 100,
		} as Database;
	}
	export function new_test(): Database {
		return {
			connectionString: "test://localhost:5432/test_db",
			maxConnections: 10,
		} as Database;
	}
	export function create_production_database(
		host: string,
		port: number,
		databaseName: string,
	): Database {
		return {
			connectionString: `postgresql://${host}:${port}/${databaseName}`,
			maxConnections: 1000,
		} as Database;
	}
	export function get_connection_info(self: Database): string {
		return `Connected to: ${self.connectionString} (max connections: ${self.maxConnections})`;
	}
	export function set_max_connections(self: Database, max: number): undefined {
		self.maxConnections = max;
	}
	export function with_max_connections(self: Database, max: number): Database {
		self.maxConnections = max;
		return self;
	}
	export function is_test_environment(self: Database): boolean {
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
	console.log(`Initial value: ${Calculator.get_value(calc)}`);
	Calculator.set_value(calc, 20.0);
	Calculator.multiply(Calculator.add(calc, 5.0), 2.0);
	console.log(`Result: ${Calculator.display(calc)}`);
	let user = User.make("alice", "alice@example.com");
	console.log(`User: ${User.get_display_name(user)}`);
	User.activate(user);
	let db = Database.new_test();
	console.log(`Database: ${Database.get_connection_info(db)}`);
	Database.with_max_connections(db, 50);
	Calculator.multiply(Calculator.add(Calculator.reset(calc), 100.0), 0.5);
	console.log(`Chained result: ${Calculator.display(calc)}`);
}
