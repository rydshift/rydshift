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
    export function make(initialValue: number): any {
        return {
            value: initialValue,
            precision: 2,
            name: "Calculator"
        };
    }
    export function create_scientific_calculator(): any {
        return {
            value: 0.0,
            precision: 10,
            name: "Scientific Calculator"
        };
    }
    export function get_pi(): number {
        return 3.2342342343;
    }
    export function create_with_precision(initialValue: number, precision: number): any {
        return {
            value: initialValue,
            precision: precision,
            name: "Custom Calculator"
        };
    }
    export function get_value(self: Calculator): number {
        return self.value;
    }
    export function set_value(self: Calculator, newValue: number): void {
        self.value = newValue;
    }
    export function reset(self: Calculator): any {
        self.value = 0.0;
        return self;
    }
    export function add(self: Calculator, other: number): any {
        self.value += other;
        return self;
    }
    export function multiply(self: Calculator, factor: number): any {
        self.value *= factor;
        return self;
    }
    export function display(self: Calculator): string {
        return undefined;
    }
    export function get_supported_operations(): any {
        return undefined;
    }
}
export namespace User {
    export function make(username: string, email: string): any {
        return {
            id: undefined,
            username: username,
            email: email,
            isActive: true
        };
    }
    export function generate_id(): number {
        return 42;
    }
    export function create_admin(username: string, email: string): any {
        let user = User.make(username, email);
        user. = true;
        return user;
    }
    export function is_valid_email(email: string): boolean {
        return email.includes("@") && email.includes(".");
    }
    export function get_display_name(self: User): string {
        return undefined;
    }
    export function deactivate(self: User): void {
        self.isActive = false;
    }
    export function activate(self: User): any {
        self.isActive = true;
        return self;
    }
    export function update_email(self: User, newEmail: string): any {
        return User.is_valid_email(newEmail) ? undefined : undefined;
    }
}
export namespace Database {
    export function new_with_connection(connectionString: string): any {
        return {
            connectionString: connectionString,
            maxConnections: 100
        };
    }
    export function new_test(): any {
        return {
            connectionString: "test://localhost:5432/test_db",
            maxConnections: 10
        };
    }
    export function create_production_database(host: string, port: number, databaseName: string): any {
        return {
            connectionString: undefined,
            maxConnections: 1000
        };
    }
    export function get_connection_info(self: Database): string {
        return undefined;
    }
    export function set_max_connections(self: Database, max: number): void {
        self.maxConnections = max;
    }
    export function with_max_connections(self: Database, max: number): any {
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
export function main(): void {
    let calc = Calculator.make(10.0);
    const scientific = Calculator.create_scientific_calculator();
    const pi = Calculator.get_pi();
    calc.setValue(20.0);
    calc.add(5.0).multiply(2.0);
    let user = User.make("alice", "alice@example.com");
    user.activate();
    let db = Database.new_test();
    db.withMaxConnections(50);
    calc.reset().add(100.0).multiply(0.5);
}
