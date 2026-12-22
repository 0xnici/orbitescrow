# OrbitEscrow

Micro-work escrow for Indonesian creators, built on Stellar Soroban for
Stellar Hacks: Full Orbit.

**Live demo:** https://0xnici.github.io/orbitescrow/web/
**Demo video (44 seconds):** https://youtu.be/O60qH5RbnpA
**Submission:** https://dorahacks.io/build/55725

## Why this exists

Small creator jobs often run on trust alone: the client fears paying for
work that never arrives, and the creator fears delivering work that never
gets paid. OrbitEscrow puts one small job in a Soroban contract instead.
A client locks XLM, the creator submits a SHA-256 proof hash of the
delivered work, and the client releases the payment. If no proof arrives
before the deadline, anyone can trigger the refund back to the client, so
funds never get stuck even if the client disappears.

## Architecture

- `contracts/orbit-escrow/src/lib.rs`: one Soroban contract. Five
  state-changing entry points (`create_and_fund`, `submit_proof`,
  `release`, `refund`, `claim_timeout_refund`) plus two read-only views
  (`get_escrow`, `escrow_count`). Every state change except the timeout
  refund requires the relevant party's authorization: the client funds,
  releases, and refunds; the creator submits proof.
- State machine: `Funded -> ProofSubmitted -> Released`, or
  `Funded -> Refunded` by client refund or timeout refund.
- `web/index.html`: static demo UI (landing, dashboard, create escrow,
  escrow details, creator delivery, client review, refund). Demo mode
  mirrors the contract state machine locally, is labelled as demo, and
  sends no transaction.
- `web/deployment.json`: the deployed testnet contract ID, transaction
  hashes, and demo accounts, loaded by the UI so judges can jump from the
  demo to the real on-chain proof. No Stellar SDK or API key is needed to
  run the demo; verification happens through the public explorer links.
- Native XLM on testnet is the Stellar Asset Contract
  `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`.

## How to run

Run the contract tests:

```sh
cargo test
```

Run the web demo:

```sh
python3 -m http.server --directory web 8000
# open http://localhost:8000
```

Build and deploy your own copy to testnet:

```sh
stellar contract build
stellar keys generate --global deployer --network testnet --fund
stellar contract deploy \
  --wasm target/wasm32v1-none/release/orbit_escrow.wasm \
  --source deployer --network testnet
```

## What is tested

`cargo test` runs 4 tests, all passing:

- `full_release_flow`: fund, proof, release, creator balance increases.
- `refund_and_timeout_paths`: client refund before proof, timeout refund
  rejected before the deadline and accepted after it, client made whole.
- `rejects_bad_input_and_wrong_state`: zero amount, past deadline, and
  release before proof are all rejected.
- `terminal_states_cannot_transition_again`: double release, refund after
  proof, proof after the deadline, and unknown escrow IDs are rejected.

## Testnet deployment (proof)

- Contract: `CDEMTAJXRIP5ZSNAL5CFHJCKXNSRCS6ZNOF64VQJHRFRQW6X2QUY6WJD`
- Explorer: https://stellar.expert/explorer/testnet/contract/CDEMTAJXRIP5ZSNAL5CFHJCKXNSRCS6ZNOF64VQJHRFRQW6X2QUY6WJD
- Deploy tx: `dbf806f35a2c52d14de189d6fdd5ec1b3668d29a6d4747f6205f5b73bf14564c`
- Demo escrow #0 fund tx: `05625c0428600da80d6b65389a55799de96ea2f21dc16882c0d841427244447b`
- Proof tx: `527e63d58aa4c4d61a1c296f8cb04388f515c6108a2dff2aae6d7ca10f32cb6c`
- Release tx: `739608ac7b1abbe19a22c75cd797976fcf5975c63270369c7a6a86df0edc169b`
- Demo client account: `GDBL3LQKNEVVY44BQINI76XBKIGDCMJJVZLYU5XXWOYEH7YRFBAZDEEL`
- Demo creator account: `GBWJSTAMWNI47WH7TGK6FWDI2CVOORAB72M6ORBFU56UYFCLR4CJEJ3Q`

Both demo accounts hold testnet XLM, checked 22 Dec 2026, so judges can
inspect balances and history on any Stellar testnet explorer.

## Dispute and arbiter boundaries

This MVP has no arbiter and no admin withdrawal. The contract only
supports release by the client after proof, refund by the client before
proof, and timeout refund to the client after the deadline with no proof.
If a client refuses to release after delivery, the public proof hash is
the evidence; resolution beyond that is out of scope for this submission
and is stated honestly in the UI. Demo mode is also labelled honestly:
it mirrors the state machine locally and is not a wallet transaction.

## Judge walkthrough (90 seconds)

0:00 Landing: one request, funds locked, proof, release. Note the honest
demo labels and the deployed testnet contract in the security section.
0:20 Launch App, Load sample escrow: dashboard lifecycle, amount, parties.
0:40 Client Review: proof hash, copy button, approve and release.
1:00 Refund tab: deadline refund path, confirmation dialog.
1:15 Explorer link: contract ID and fund, proof, release transactions.
1:30 Close: repo, tests, README commands reproduce everything.

## Next steps

- Wallet signing in the web UI so clients and creators transact from the
  browser instead of the labelled demo mode.
- Stablecoin support (for example testnet USDC) next to native XLM.
- An optional arbiter role for disputed deliveries, designed so the
  arbiter can only split or refund, never withdraw to itself.
- Creator reputation from completed escrows, readable by other contracts.

## License

MIT
