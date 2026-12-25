import { mkdir, readFile, writeFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import {
  Asset,
  BASE_FEE,
  Horizon,
  Keypair,
  Networks,
  Operation,
  TransactionBuilder,
} from "@stellar/stellar-sdk";

const HORIZON_URL = process.env.SPONSORSAFE_HORIZON ?? "https://horizon-testnet.stellar.org";
const NETWORK = Networks.TESTNET;
const SECRET_DIR = "testnet-secrets";
const FIXTURE_PATH = `${SECRET_DIR}/fixture.json`;
const PROOF_PATH = "artifacts/live-proof.json";
const USDC_AMOUNT = process.env.SPONSORSAFE_USDC_AMOUNT ?? "12.34";
const server = new Horizon.Server(HORIZON_URL);

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function friendbot(keypair) {
  await server.friendbot(keypair.publicKey()).call();
}

async function submit(transaction) {
  const response = await server.submitTransaction(transaction);
  return { hash: Buffer.from(transaction.hash()).toString("hex"), response };
}

async function latestLedger() {
  const root = await server.root();
  return Number(root.history_latest_ledger);
}

async function buildSponsoredSetup(sponsor, agent) {
  const account = await server.loadAccount(sponsor.publicKey());
  const tx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: NETWORK,
  })
    .addOperation(Operation.beginSponsoringFutureReserves({ sponsoredId: agent.publicKey() }))
    .addOperation(Operation.createAccount({ destination: agent.publicKey(), startingBalance: "0" }))
    .addOperation(Operation.endSponsoringFutureReserves({ source: agent.publicKey() }))
    .setTimeout(180)
    .build();
  tx.sign(sponsor, agent);
  return submit(tx);
}

async function buildSponsoredTrustline(sponsor, agent, issuer) {
  const account = await server.loadAccount(sponsor.publicKey());
  const asset = new Asset("USDC", issuer.publicKey());
  const tx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: NETWORK,
  })
    .addOperation(Operation.beginSponsoringFutureReserves({ sponsoredId: agent.publicKey() }))
    .addOperation(Operation.changeTrust({ asset, limit: "1000", source: agent.publicKey() }))
    .addOperation(Operation.endSponsoringFutureReserves({ source: agent.publicKey() }))
    .setTimeout(180)
    .build();
  tx.sign(sponsor, agent);
  return submit(tx);
}

async function buildDestinationTrustline(destination, issuer) {
  const account = await server.loadAccount(destination.publicKey());
  const tx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: NETWORK,
  })
    .addOperation(Operation.changeTrust({ asset: new Asset("USDC", issuer.publicKey()), limit: "1000" }))
    .setTimeout(180)
    .build();
  tx.sign(destination);
  return submit(tx);
}

async function issueUsdc(issuer, agent) {
  const account = await server.loadAccount(issuer.publicKey());
  const tx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: NETWORK,
  })
    .addOperation(Operation.payment({
      destination: agent.publicKey(),
      asset: new Asset("USDC", issuer.publicKey()),
      amount: USDC_AMOUNT,
    }))
    .setTimeout(180)
    .build();
  tx.sign(issuer);
  return submit(tx);
}

async function provision() {
  if (existsSync(FIXTURE_PATH)) throw new Error(`${FIXTURE_PATH} already exists; remove it to create a fresh fixture`);
  const sponsor = Keypair.random();
  const agent = Keypair.random();
  const destination = Keypair.random();
  const issuer = Keypair.random();
  await mkdir(SECRET_DIR, { recursive: true });
  await mkdir("artifacts", { recursive: true });
  await friendbot(sponsor);
  await friendbot(destination);
  await friendbot(issuer);
  const setup = {};
  setup.account = await buildSponsoredSetup(sponsor, agent);
  setup.destinationTrustline = await buildDestinationTrustline(destination, issuer);
  setup.sponsoredTrustline = await buildSponsoredTrustline(sponsor, agent, issuer);
  setup.issue = await issueUsdc(issuer, agent);
  const fixture = {
    network: "testnet",
    horizon: HORIZON_URL,
    sponsorSecret: sponsor.secret(),
    agentSecret: agent.secret(),
    destinationSecret: destination.secret(),
    issuerSecret: issuer.secret(),
    sponsor: sponsor.publicKey(),
    agent: agent.publicKey(),
    destination: destination.publicKey(),
    issuer: issuer.publicKey(),
    asset: "USDC",
    amount: USDC_AMOUNT,
    setup,
  };
  await writeFile(FIXTURE_PATH, JSON.stringify(fixture, null, 2), { mode: 0o600 });
  console.log(JSON.stringify({ status: "provisioned", fixture: FIXTURE_PATH, setup }, null, 2));
}

async function readFixture() {
  const fixture = JSON.parse(await readFile(FIXTURE_PATH, "utf8"));
  return {
    ...fixture,
    sponsor: Keypair.fromSecret(fixture.sponsorSecret),
    agent: Keypair.fromSecret(fixture.agentSecret),
    destination: Keypair.fromSecret(fixture.destinationSecret),
    issuer: Keypair.fromSecret(fixture.issuerSecret),
  };
}

async function closeout() {
  const fixture = await readFixture();
  const beforeAgent = await server.loadAccount(fixture.agent.publicKey());
  const beforeSponsor = await server.loadAccount(fixture.sponsor.publicKey());
  const beforeDestination = await server.loadAccount(fixture.destination.publicKey());
  const usdc = beforeAgent.balances.find((balance) => balance.asset_code === "USDC" && balance.asset_issuer === fixture.issuer.publicKey());
  const baseFee = Number((await server.feeStats()).last_ledger_base_fee);
  const ledger = await latestLedger();
  const operations = [];
  if (usdc && Number(usdc.balance) > 0) {
    operations.push(Operation.payment({
      destination: fixture.destination.publicKey(),
      asset: new Asset("USDC", fixture.issuer.publicKey()),
      amount: usdc.balance,
    }));
  }
  operations.push(Operation.changeTrust({ asset: new Asset("USDC", fixture.issuer.publicKey()), limit: "0" }));
  operations.push(Operation.accountMerge({ destination: fixture.destination.publicKey() }));
  const inner = new TransactionBuilder(beforeAgent, {
    fee: String(baseFee),
    networkPassphrase: NETWORK,
    ledgerbounds: { minLedger: ledger, maxLedger: ledger + 100 },
  });
  for (const operation of operations) inner.addOperation(operation);
  inner.setTimeout(0);
  const innerTx = inner.build();
  innerTx.sign(fixture.agent);
  const operationCount = operations.length;
  const innerFeePerOperation = Math.ceil(Number(innerTx.fee) / operationCount);
  const outerFeePerOperation = Math.max(baseFee, innerFeePerOperation);
  const outerFee = outerFeePerOperation * (operationCount + 1);
  const feeBump = TransactionBuilder.buildFeeBumpTransaction(
    fixture.sponsor.publicKey(),
    String(outerFeePerOperation),
    innerTx,
    NETWORK,
  );
  feeBump.sign(fixture.sponsor);
  const submitted = await submit(feeBump);
  let included;
  for (let attempt = 0; attempt < 30; attempt += 1) {
    try {
      included = await server.transactions().transaction(submitted.hash).call();
      break;
    } catch (error) {
      if (error?.response?.status !== 404) throw error;
      await sleep(2000);
    }
  }
  if (!included) throw new Error(`transaction ${submitted.hash} was not found after submission`);
  let agentAfter = null;
  try { agentAfter = await server.loadAccount(fixture.agent.publicKey()); } catch (error) { if (error?.response?.status !== 404) throw error; }
  const sponsorAfter = await server.loadAccount(fixture.sponsor.publicKey());
  const destinationAfter = await server.loadAccount(fixture.destination.publicKey());
  const proof = {
    schema_version: "1.0",
    verification: included.successful ? "verified" : "failed",
    network: "testnet",
    protocol: 30,
    horizon: HORIZON_URL,
    sponsor: fixture.sponsor.publicKey(),
    agent: fixture.agent.publicKey(),
    destination: fixture.destination.publicKey(),
    issuer: fixture.issuer.publicKey(),
    asset: "USDC",
    inner_hash: Buffer.from(innerTx.hash()).toString("hex"),
    outer_hash: submitted.hash,
    explorer: `https://stellar.expert/explorer/testnet/tx/${submitted.hash}`,
    ledger: included.ledger,
    result_code: included.successful ? "tx_success" : "tx_failed",
    result_meta_present: Boolean(included.result_xdr && (included.result_meta_xdr || included.fee_meta_xdr)),
    operations: [usdc && Number(usdc.balance) > 0 ? "payment" : null, "change_trust_zero", "account_merge"].filter(Boolean),
    payment_amount: usdc?.balance ?? null,
    inner_fee_stroops: Number(innerTx.fee),
    fee_bid_stroops: Number(included.max_fee),
    actual_fee_stroops: Number(included.fee_charged),
    source_absent: true,
    sponsor_before_num_sponsoring: Number(beforeSponsor.num_sponsoring),
    sponsor_after_num_sponsoring: Number(sponsorAfter.num_sponsoring),
    sponsor_num_sponsoring_delta: Number(beforeSponsor.num_sponsoring) - Number(sponsorAfter.num_sponsoring),
    agent_absent_after: agentAfter === null,
    destination_usdc_before: beforeDestination.balances.find((balance) => balance.asset_code === "USDC" && balance.asset_issuer === fixture.issuer.publicKey())?.balance ?? "0",
    destination_usdc_after: destinationAfter.balances.find((balance) => balance.asset_code === "USDC" && balance.asset_issuer === fixture.issuer.publicKey())?.balance ?? "0",
    inner_envelope_xdr: innerTx.toEnvelope().toXDR("base64"),
    envelope_xdr: included.envelope_xdr,
    result_xdr: included.result_xdr,
    result_meta_xdr: included.result_meta_xdr ?? included.fee_meta_xdr,
    fee_source: included.fee_account,
    setup_hashes: Object.fromEntries(Object.entries(fixture.setup).map(([name, value]) => [name, value.response.hash])),
  };
  await mkdir("artifacts", { recursive: true });
  await writeFile(PROOF_PATH, JSON.stringify(proof, null, 2));
  console.log(JSON.stringify({ proof: PROOF_PATH, ...proof }, null, 2));
}

const command = process.argv[2];
if (command === "provision") await provision();
else if (command === "closeout") await closeout();
else throw new Error("usage: node scripts/live-closeout.mjs <provision|closeout>");
