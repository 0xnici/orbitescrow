# OrbitEscrow

Micro-work escrow for Indonesian creators, built on Stellar Soroban for
Stellar Hacks: Full Orbit.

**Live demo:** https://0xnici.github.io/orbitescrow/web/
**Demo video (54 seconds):** https://www.youtube.com/watch?v=EbW2dfagOEk
**Submission:** https://dorahacks.io/build/55725

## Why this exists

Small creator jobs often run on trust alone: the client fears paying for
work that never arrives, and the creator fears delivering work that never
gets paid. OrbitEscrow puts one small job in a Soroban contract instead.
A client locks XLM, the creator submits a SHA-256 proof hash of the
delivered work, and the client releases the payment. If no proof arrives
before the deadline, anyone can trigger the refund back to the client, so
funds never get stuck even if the client disappears.

The starting wedge is Indonesian creators and freelancers paid by clients
in other countries. Cross-border payment cost is the concrete pain:
the World Bank Remittance Prices Worldwide data for Q3 2025 puts the
average cost of sending US$200 to Indonesia at 5.13%, and the
United States to Indonesia corridor at 5.71%
(https://remittanceprices.worldbank.org/corridor/United-States/Indonesia?order=field_speed_actual&sort=asc).
On Stellar, the minimum inclusion fee is 100 stroops, or 0.00001 XLM,
per operation (Stellar developer docs:
https://developers.stellar.org/docs/learn/fundamentals/fees-resource-limits-metering).
For a small job, that fee difference is the difference between a payment
rail that fits micro-work and one that eats the job.

This is also the Full Orbit idea: one complete orbit around a Stellar
payment, Lock, Proof, Release, or Refund, with every state change
authorized by the right party and verifiable on-chain. Indonesia is the
wedge, not a wall. The protocol is open to any client and creator pair
anywhere.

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
- Live verification panel in `web/index.html`: one click reads the demo
  client and creator balances, the fund, proof, and release transaction
  status, and the latest ledger straight from Horizon testnet
  (https://horizon-testnet.stellar.org), each with an explorer link.
  It is read-only: no wallet, no signing, no funds move.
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

`cargo test` runs 8 tests, all passing:

- `full_release_flow`: fund, proof, release, creator balance increases.
- `refund_and_timeout_paths`: client refund before proof, timeout refund
  rejected before the deadline and accepted after it, client made whole.
- `rejects_bad_input_and_wrong_state`: zero amount, past deadline, and
  release before proof are all rejected.
- `terminal_states_cannot_transition_again`: double release, refund after
  proof, proof after the deadline, and unknown escrow IDs are rejected.
- `rejects_negative_amount_and_deadline_not_in_future`: negative amount
  and a deadline that is not in the future are rejected, funds untouched.
- `deadline_boundary_proof_ok_timeout_not_yet`: at the exact deadline,
  proof is accepted and timeout refund is not; after it, timeout works.
- `separate_escrows_have_independent_ids_and_funds`: two escrows keep
  separate IDs and funds, releasing one does not touch the other.
- `auth_is_required_from_the_right_party`: the authorized party is
  proven per entry point, and privileged paths fail without auth.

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

## Roadmap

What already runs today is everything above: the deployed Soroban
contract, the demo UI, the live read-only verification panel, and the
8 Rust tests. What follows is not built yet. It is the direction,
stated separately so judges can tell shipped work from plans.

Current limitations, stated plainly: escrows live in instance storage
rather than per-escrow persistent storage, the token is accepted per
call without an allowlist, and after proof the client can delay release
because there is no auto-release yet.

Next step, milestone escrow with a review window: split one job into
milestones, each with its own proof hash. After proof, the client has a
fixed review window to release or dispute. If the client goes quiet,
the creator can claim the milestone after the window, so silence cannot
hold payment hostage. This follows the pattern proven by milestone
escrow designs on other chains, used here as reference patterns only:
ChainLancer on Ethereum
(https://michael-wzl.github.io/portfolio/portfolio-5/) and a
milestone escrow on Base (https://github.com/danolekh/milestone-escrow)
both pair milestone releases with a review window and an auto-claim
path. OrbitEscrow has not built this yet; the deployed contract is the
single-payment version described above.

Longer term, dispute resolution on proof evidence: today the public
proof hash is the evidence and there is no arbiter. The planned design
adds an optional arbiter who can only split or refund between the two
parties, never withdraw to itself, deciding from the on-chain proof
hash and delivery record.

Supporting fixes, in order:

- Persistent storage per escrow with TTL extension on every touch.
- Token allowlist so only approved assets can fund an escrow.
- Wallet signing in the web UI so clients and creators transact from the
  browser instead of the labelled demo mode.
- Stablecoin support (for example testnet USDC) next to native XLM.
- Creator reputation from completed escrows, readable by other contracts.

## License

MIT
