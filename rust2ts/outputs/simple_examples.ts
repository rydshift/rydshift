export function add(a: number, b: number): number {
    return a + b;
}
export interface Person {
    name: string;
    age: number;
    email: any;
}
export type Color = "Red" | "Blue" | "Green";
export type Message = any;
export namespace Person {
    export function make(name: string, age: number): any {
        return {
            name: name,
            age: age,
            email: undefined
        };
    }
    export function set_email(self: Person, email: string): void {
        self.email = undefined;
    }
    export function greet(self: Person): string {
        return undefined;
    }
}
export function processNumbers(numbers: any): any {
    return numbers.filter(()=>x > 0).map(()=>x * 2);
}
export function main(): void {
    let person = Person.make("Alice", 30);
    person.setEmail("alice@example.com");
    const numbers = undefined;
    const processed = processNumbers(numbers);
}
