# OrbitEscrow

Micro-work escrow for Indonesian creators, built on Stellar Soroban.

A client locks XLM for one small job. The creator submits a SHA-256 proof
hash of the delivered work. The client releases the payment. If no proof
arrives before the deadline, anyone can trigger the refund back to the
client, so funds never get stuck.

## Contract

`contracts/orbit-escrow` — one Soroban contract, five entry points:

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
