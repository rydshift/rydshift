export namespace closureTypesTest {
    export function testClosureWithExplicitTypes(): number {
        const add = (x: number, y: number)=>x + y;
        return undefined;
    }
    export function testClosureInIterator(): undefined {
        const nums = [
            1,
            2,
            3,
            4,
            5
        ];
        const doubled = nums.map((x: number)=>x * 2);
        (()=>{
            console.log(`${Array.isArray(doubled) ? doubled.join(",") : doubled}`);
        })();
    }
    export function testFilterClosure(): undefined {
        const nums = [
            1,
            2,
            3,
            4,
            5
        ];
        const evens = nums.filter((n: number)=>{
                ...n
            } % 2 === 0);
        (()=>{
            console.log(`${Array.isArray(evens) ? evens.join(",") : evens}`);
        })();
    }
    export function main(): undefined {
        const result = testClosureWithExplicitTypes();
        (()=>{
            console.log(`Result: ${result}`);
        })();
        testClosureInIterator();
        testFilterClosure();
    }
}
