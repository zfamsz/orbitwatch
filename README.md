# OrbitWatch

![OrbitWatch logo](logo.png)

On-chain registry of scam reports for Stellar addresses and assets.
The Soroban contract only stores data — it never holds or moves funds.

Built for Stellar Hacks: Full Orbit (DoraHacks). Testnet only for now.

## How it works

- `add_report(reporter, target, category, evidence_hash)` — file a report
  about an address or asset identifier. Returns the report id.
- `vote(report_id, voter, support)` — one vote per address per report;
  the reporter cannot vote on their own report.
- `get_report(report_id)`, `list_by_target(target)` — read reports back.
- `risk_score(target)` — 10 points per report, +5 per supporting vote,
  -5 per opposing vote, never below zero.

## Run it

Prerequisites: Rust (stable, via rustup), the `wasm32v1-none` target, and
the Stellar CLI.

```bash
rustup target add wasm32v1-none
cargo test
stellar contract build
```

Deploy to testnet and invoke (fill in your own testnet identity):

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/orbitwatch.wasm \
  --source <your-testnet-identity> \
  --network testnet
```

## Live on Stellar testnet

- Contract ID: `CC22Q6G7D7LYP75UMXGXMT3BPXYMYLOBUJ7RFIW6BA36PIHILHCNAHLO`
- Explorer: https://stellar.expert/explorer/testnet/contract/CC22Q6G7D7LYP75UMXGXMT3BPXYMYLOBUJ7RFIW6BA36PIHILHCNAHLO
- WASM hash: `4a9656750912a45ce852698cc0bb7e3cf5382ab3bf62c7363bf13630742b4ee3`

Example transactions (testnet):

- Deploy (upload WASM): [4d7f7cb3…8aa451](https://stellar.expert/explorer/testnet/tx/4d7f7cb388b51d4fc57bc4120892942b7884560ca3fb1054be7cc8a3848aa451)
- Deploy (create contract): [62aef08a…1dcc30](https://stellar.expert/explorer/testnet/tx/62aef08a81edc9611252bdd10ecf82bc533403c1bf31ec7c0af41d39041dcc30)
- `add_report` (returns id `0`): [2757a0ea…a310935](https://stellar.expert/explorer/testnet/tx/2757a0eaf7ec54172043e62f7c7aeefbd7717904e6ef44b2b81509a17e310935)
- `vote` (support, report 0): [bde2df91…19cb194](https://stellar.expert/explorer/testnet/tx/bde2df91896e6bccade00b8c59c7e264aeceaa2693e786f1e0c7c439a19cb194)

Read-back after those calls (via simulated `contract invoke`):
`target_stats(GDEMO-SUSPECT-1)` → `{reports:1, up_votes:1, down_votes:0}`,
`risk_score(GDEMO-SUSPECT-1)` → `15` (10 per report + 5 per supporting vote).

## Status

- Contract: implemented and unit-tested locally (5/5 tests passing,
  17 Dec 2026).
- Testnet deployment: **live** — see contract ID and tx hashes above.
- Frontend: local static page (see below), running in demo mode.

## Frontend

`frontend/index.html` is a single self-contained page (no external CDN,
no wallet connection). Open it directly in a browser:

- Light/dark mode toggle, saved in `localStorage`.
- Target lookup with risk score and report list.
- Add-report and vote forms in local demo mode with clearly labelled
  sample data, mirroring the contract rules (one vote per address,
  no self-votes, same risk-score formula).
- Testnet contract ID shown above; the page itself runs in local demo
  mode and does not send transactions.

Demo entries are sample data only and are not on-chain.
