import { execSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import crypto from 'node:crypto';
import * as StellarSdk from '@stellar/stellar-sdk';

const RPC = 'https://soroban-testnet.stellar.org';
const PASSPHRASE = StellarSdk.Networks.TESTNET;
const server = new StellarSdk.rpc.Server(RPC);
const secret = name => execSync(`$HOME/workspace/tools/stellar/stellar keys secret ${name}`, { encoding: 'utf8' }).trim().split('\n').pop();
const deployer = StellarSdk.Keypair.fromSecret(secret('orbitdeployer'));
const creator = StellarSdk.Keypair.fromSecret(secret('orbitcreator'));
const XLM_SAC = 'CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC';

async function send(tx, signer) {
  tx.sign(signer);
  const sim = await server.simulateTransaction(tx);
  if (StellarSdk.rpc.Api.isSimulationError(sim)) throw new Error('sim: ' + sim.error);
  const prepared = StellarSdk.rpc.assembleTransaction(tx, sim).build();
  prepared.sign(signer);
  const res = await server.sendTransaction(prepared);
  if (res.status === 'ERROR') throw new Error('send: ' + JSON.stringify(res.errorResult));
  let got = await server.getTransaction(res.hash);
  while (got.status === 'NOT_FOUND') {
    await new Promise(r => setTimeout(r, 2000));
    got = await server.getTransaction(res.hash);
  }
  if (got.status !== 'SUCCESS') throw new Error('tx failed ' + res.hash);
  return { hash: res.hash, returnValue: got.returnValue };
}
async function buildTx(source, op) {
  const account = await server.getAccount(source.publicKey());
  return new StellarSdk.TransactionBuilder(account, { fee: '1000000', networkPassphrase: PASSPHRASE })
    .addOperation(op).setTimeout(120).build();
}

// 1. upload wasm
const wasm = readFileSync(new URL('../target/wasm32v1-none/release/orbit_escrow.wasm', import.meta.url));
let tx = await buildTx(deployer, StellarSdk.Operation.uploadContractWasm({ wasm }));
let r = await send(tx, deployer);
const wasmHash = StellarSdk.scValToNative(r.returnValue);
console.log('wasm uploaded', r.hash);

// 2. create contract
const salt = crypto.randomBytes(32);
tx = await buildTx(deployer, StellarSdk.Operation.createCustomContract({
  address: new StellarSdk.Address(deployer.publicKey()),
  wasmHash: Buffer.from(wasmHash, 'hex'),
  salt,
}));
r = await send(tx, deployer);
const contractId = StellarSdk.Address.fromScVal(r.returnValue).toString();
console.log('contract', contractId, 'deploy tx', r.hash);
const deployTx = r.hash;

// 3. demo escrow: fund 25 XLM, proof, release
const contract = new StellarSdk.Contract(contractId);
const deadline = Math.floor(Date.now() / 1000) + 3 * 86400;
tx = await buildTx(deployer, contract.call('create_and_fund',
  new StellarSdk.Address(deployer.publicKey()).toScVal(),
  new StellarSdk.Address(creator.publicKey()).toScVal(),
  new StellarSdk.Address(XLM_SAC).toScVal(),
  StellarSdk.nativeToScVal(250_000_000n, { type: 'i128' }),
  StellarSdk.nativeToScVal(BigInt(deadline), { type: 'u64' })));
r = await send(tx, deployer);
const escrowId = StellarSdk.scValToNative(r.returnValue);
console.log('escrow', escrowId.toString(), 'fund tx', r.hash);
const demoTx = r.hash;

const proof = crypto.createHash('sha256').update('Logo for a coffee stall|delivered').digest();
tx = await buildTx(creator, contract.call('submit_proof',
  StellarSdk.nativeToScVal(escrowId, { type: 'u64' }),
  StellarSdk.xdr.ScVal.scvBytes(proof)));
r = await send(tx, creator);
console.log('proof tx', r.hash);
const proofTx = r.hash;

tx = await buildTx(deployer, contract.call('release', StellarSdk.nativeToScVal(escrowId, { type: 'u64' })));
r = await send(tx, deployer);
console.log('release tx', r.hash);
const releaseTx = r.hash;

writeFileSync(new URL('../web/deployment.json', import.meta.url), JSON.stringify({
  network: 'testnet', contract_id: contractId, deploy_tx: deployTx, demo_tx: demoTx,
  proof_tx: proofTx, release_tx: releaseTx, escrow_id: escrowId.toString(),
  client: deployer.publicKey(), creator: creator.publicKey(),
}, null, 2));
console.log('deployment.json written');
