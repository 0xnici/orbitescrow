# OrbitEscrow

Micro-work escrow for Indonesian creators, built on Stellar Soroban.

A client locks XLM for one small job. The creator submits a SHA-256 proof
hash of the delivered work. The client releases the payment. If no proof
arrives before the deadline, anyone can trigger the refund back to the
client, so funds never get stuck.

## Contract

`contracts/orbit-escrow`: one Soroban contract, five entry points:

- `create_and_fund(client, creator, token, amount, deadline)` locks funds
- `submit_proof(id, proof_hash)` creator commits the delivery hash
- `release(id)` client pays the creator after proof
- `refund(id)` client takes funds back before proof
- `claim_timeout_refund(id)` anyone refunds the client after the deadline

State machine: `Funded -> ProofSubmitted -> Released`, or
`Funded -> Refunded` by client refund or timeout.

## Run the tests

```sh
cargo test
```

## Build and deploy to testnet

```sh
stellar contract build
stellar keys generate --global deployer --network testnet --fund
stellar contract deploy \
  --wasm target/wasm32v1-none/release/orbit_escrow.wasm \
  --source deployer --network testnet
```

Native XLM on testnet is the Stellar Asset Contract
`CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`.

## Web demo

Open `web/index.html` in a browser, or serve the folder:

```sh
python3 -m http.server --directory web 8080
```

Demo mode mirrors the contract state machine locally and sends no
transaction. `web/deployment.json` holds the deployed contract ID and
transaction hashes for verification on a Stellar explorer.

## License

MIT

## Testnet deployment (proof)

- Contract: `CDEMTAJXRIP5ZSNAL5CFHJCKXNSRCS6ZNOF64VQJHRFRQW6X2QUY6WJD`
- Deploy tx: `dbf806f35a2c52d14de189d6fdd5ec1b3668d29a6d4747f6205f5b73bf14564c`
- Demo escrow #0 fund tx: `05625c0428600da80d6b65389a55799de96ea2f21dc16882c0d841427244447b`
- Proof tx: `527e63d58aa4c4d61a1c296f8cb04388f515c6108a2dff2aae6d7ca10f32cb6c`
- Release tx: `739608ac7b1abbe19a22c75cd797976fcf5975c63270369c7a6a86df0edc169b`
- Explorer: https://stellar.expert/explorer/testnet/contract/CDEMTAJXRIP5ZSNAL5CFHJCKXNSRCS6ZNOF64VQJHRFRQW6X2QUY6WJD

Run the web demo: `cd web && python3 -m http.server 8000` then open http://localhost:8000

## Dispute and arbiter boundaries

This MVP has no arbiter and no admin withdrawal. The contract only supports:
release by the client after proof, refund by the client before proof, and
timeout refund to the client after the deadline with no proof. If a client
refuses to release after delivery, the public proof hash is the evidence;
resolution beyond that is out of scope for this submission and is stated
honestly in the UI.

## Exact commands

```bash
cargo test
stellar contract build
cd web && python3 -m http.server 8000
# open http://localhost:8000
```

## Judge walkthrough (90 seconds)

0:00 Landing: one request, funds locked, proof, release. Note the honest
demo labels and the deployed testnet contract in the security section.
0:20 Launch App, Load sample escrow: dashboard lifecycle, amount, parties.
0:40 Client Review: proof hash, copy button, approve and release.
1:00 Refund tab: deadline refund path, confirmation dialog.
1:15 Explorer link: contract ID and fund, proof, release transactions.
1:30 Close: repo, tests, README commands reproduce everything.
