# Deployment Guide: `deploy.mjs` vs Makefile Targets

This repo has two independent, non-interchangeable ways to deploy a contract.
Neither is a drop-in replacement for the other — pick based on what you need.

## `scripts/deploy.mjs` (Node.js)

Used by the backend to deploy a contract programmatically.

- Uploads the WASM and creates the contract instance only.
- **Does not call `initialize`** — the deployed contract has no admin,
  oracle, treasury, or fee configured until something else initializes it.
- Writes the deployment record (`contractName`, `contractAddress`, `wasmHash`,
  `network`, `rpcUrl`, `ledger`) as JSON to stdout, or to a file via `--out`.
- Usage: `DEPLOYER_SECRET=S... node scripts/deploy.mjs <wasm-path> [name] [--out <file>]`

Use this when a caller (e.g. the backend) needs to deploy and initialize in
separate, controlled steps, or needs the deployment record returned
programmatically instead of written to a fixed location.

## Makefile targets (`deploy-escrow`, `deploy-milestones`, `deploy-maintenance-pool`)

Used for manual/CLI deployment via `stellar contract deploy`.

- Deploys the WASM **and calls `initialize`** in one step, using
  `ADMIN`, `ORACLE`, `TREASURY`, and `FEE_BPS` environment variables.
- Writes the deployment record to `deployments/$(NETWORK)/<contract>.json`.
- Usage: `make deploy-escrow NETWORK=testnet ADMIN=... ORACLE=... TREASURY=... FEE_BPS=...`
  (or `make deploy` to deploy and initialize all three contracts).

Use this for a one-shot, fully-initialized deployment from the command line.

## Choosing

Neither path is designated canonical; they serve different callers:

- Deploying from the backend, or need the uninitialized-then-initialize
  split? Use `deploy.mjs`.
- Deploying by hand (or in CI) and want initialize to happen atomically
  with deploy? Use the Makefile targets.

Do not mix them for the same contract instance without checking which steps
already ran — `deploy.mjs` leaves a contract uninitialized, and calling a
Makefile target's `initialize` step separately against an address it didn't
create is unsupported.
