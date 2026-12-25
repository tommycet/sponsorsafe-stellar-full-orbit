import { readFile } from "node:fs/promises";

const proof = JSON.parse(await readFile("artifacts/live-proof.json", "utf8"));
console.log("SponsorSafe — cooperative sponsored-account closeout");
console.log("");
console.log(`Agent: ${proof.agent}`);
console.log(`Asset moved: ${proof.payment_amount} ${proof.asset} -> ${proof.destination}`);
console.log(`Atomic plan: ${proof.operations.join(" -> ")}`);
console.log(`Sponsor fee source: ${proof.fee_source}`);
console.log(`Actual fee: ${proof.actual_fee_stroops} stroops`);
console.log(`Sponsorship entries released: ${proof.sponsor_num_sponsoring_delta}`);
console.log(`Agent absent after inclusion: ${proof.agent_absent_after}`);
console.log(`Proof: ${proof.explorer}`);
console.log("");
console.log("This is a live testnet proof, not a simulation.");
