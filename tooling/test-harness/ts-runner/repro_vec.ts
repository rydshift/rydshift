
import { Vec } from "../../mirror/typescript/index";

try {
    const v = new Vec([1, 2, 3]);
    console.log("v[0] =", v[0]);
    v[0] = 10;
    console.log("v[0] after set =", v[0]);
    console.log("v.len() =", v.len());
    console.log("v instanceof Vec =", v instanceof Vec);
    
    const v2 = new Vec();
    v2.push(5);
    console.log("v2[0] =", v2[0]);

    // Check if JSON stringify works as expected (maybe?)
    console.log("JSON:", JSON.stringify(v));

} catch (e) {
    console.error("Error:", e);
}
