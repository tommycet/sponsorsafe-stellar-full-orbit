import { readFile } from "node:fs/promises";
import { Horizon, TransactionBuilder, Networks } from "@stellar/stellar-sdk";

const path = process.argv[2] ?? "artifacts/live-proof.json";
const proof = JSON.parse(await readFile(path, "utf8"));
const fail = (message) => { throw new Error(message); };
const hash = (value) => /^[0-9a-f]{64}$/.test(value);
if (proof.verification !== "verified") fail("proof is not verified");
if (proof.protocol !== 30 || proof.network !== "testnet") fail("wrong network or protocol");
if (!hash(proof.inner_hash) || !hash(proof.outer_hash)) fail("invalid public hash");
if (JSON.stringify(proof.operations) !== JSON.stringify(["payment", "change_trust_zero", "account_merge"])) fail("operation order mismatch");
if (!proof.source_absent || !proof.agent_absent_after || proof.sponsor_num_sponsoring_delta !== 3) fail("final-state invariant failed");
if (!proof.result_meta_present || proof.fee_source !== proof.sponsor) fail("missing result/meta or wrong fee source");

const server = new Horizon.Server(proof.horizon);
const outer = await server.transactions().transaction(proof.outer_hash).call();
if (!outer.successful || outer.id !== proof.outer_hash || outer.fee_account !== proof.sponsor) fail("outer transaction mismatch");
if (!outer.result_xdr || !outer.fee_meta_xdr) fail("public result/meta is incomplete");
const inner = await server.transactions().transaction(proof.inner_hash).call();
if (!inner.successful || inner.id !== proof.inner_hash) fail("inner transaction lookup failed");
const parsedOuter = TransactionBuilder.fromXDR(proof.envelope_xdr, "base64", Networks.TESTNET);
const parsedInner = parsedOuter.innerTransaction;
if (parsedOuter.feeSource !== proof.sponsor || parsedOuter.signatures.length !== 1 || parsedInner.signatures.length < 1) fail("signature or fee-source envelope check failed");
if (String(parsedOuter.fee) !== String(proof.fee_bid_stroops)) fail("fee bid does not match included envelope");
if (parsedInner.timeBounds?.maxTime !== "0" || !parsedInner.ledgerBounds) fail("finite ledger bounds are missing");
const [payment, changeTrust, merge] = parsedInner.operations;
if (payment.type !== "payment" || payment.destination !== proof.destination || payment.asset.code !== proof.asset || payment.asset.issuer !== proof.issuer || payment.amount !== proof.payment_amount) fail("payment fields do not match proof");
if (changeTrust.type !== "changeTrust" || changeTrust.line.code !== proof.asset || changeTrust.line.issuer !== proof.issuer || changeTrust.limit !== "0.0000000") fail("trustline close fields do not match proof");
if (merge.type !== "accountMerge" || merge.destination !== proof.destination) fail("merge destination does not match proof");
if (parsedInner.operations.some((operation) => operation.source !== undefined)) fail("operation source was explicit");
try {
  await server.loadAccount(proof.agent);
  fail("agent account still exists");
} catch (error) {
  if (error?.response?.status !== 404) throw error;
}
console.log(JSON.stringify({ verified: true, outer_hash: outer.id, inner_hash: inner.id, ledger: outer.ledger, actual_fee_stroops: Number(outer.fee_charged) }, null, 2));
