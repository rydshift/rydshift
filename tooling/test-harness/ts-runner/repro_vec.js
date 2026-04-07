"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const index_1 = require("../../mirror/typescript/index");
try {
    const v = new index_1.Vec([1, 2, 3]);
    console.log("v[0] =", v[0]);
    v[0] = 10;
    console.log("v[0] after set =", v[0]);
    console.log("v.len() =", v.len());
    console.log("v instanceof Vec =", v instanceof index_1.Vec);
    const v2 = new index_1.Vec();
    v2.push(5);
    console.log("v2[0] =", v2[0]);
    // Check if JSON stringify works as expected (maybe?)
    console.log("JSON:", JSON.stringify(v));
}
catch (e) {
    console.error("Error:", e);
}
