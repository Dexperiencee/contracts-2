# Contract Version Migration Guide

All three contracts (`escrow`, `milestones`, `maintenance-pool`) share the
same versioning convention: a `CONTRACT_VERSION: u32` constant in each
crate's `lib.rs`, an admin-gated `upgrade` entrypoint, and an admin-gated
`migrate` entrypoint. This guide explains the versioning scheme, what
constitutes a version bump, and how to actually perform a migration.
It complements [`upgrade-storage-migration-design.md`](./upgrade-storage-migration-design.md),
which covers the underlying Soroban upgrade mechanism in more depth.

## Versioning scheme

* Each contract stores its current version under `DataKey::Version` in
  instance storage.
* `initialize` writes `Version = CONTRACT_VERSION` directly — a freshly
  deployed contract always starts already "migrated" to the code's current
  version. `migrate` is only ever needed for a contract that was deployed
  (and `initialize`d) under an *older* version of the code and is now being
  upgraded to newer wasm.
* A contract with no `Version` key at all (deployed before the versioning
  scheme existed, i.e. `CONTRACT_VERSION` was introduced) reads back as
  version `0` via `unwrap_or(0)`.
* All three contracts are currently at `CONTRACT_VERSION = 2`.

### What constitutes a version bump

Bump `CONTRACT_VERSION` when a change alters the **on-chain storage
layout** in a way that isn't automatically backward-compatible — for
example, changing a `#[contracttype]` struct's field order/types, or
changing what a `DataKey` variant maps to. Soroban has no automatic schema
migration, so any such change needs `migrate` to know how to transform
old-shape data into the new shape (or, if no real transform is needed,
to simply record that the new code is now in effect).

Purely additive, backward-compatible changes (e.g. a new optional field that
defaults sensibly when absent) do not strictly require a version bump, but
contributors should still bump when in doubt — `migrate` rejecting an
unexpected `from_version` is a safe failure mode; silently running new code
against storage nobody verified is not.

## The two-step upgrade-then-migrate process

Upgrading a live contract is **always** two separate transactions, in order:

1. **`upgrade(new_wasm_hash)`** — runs in the *old* code. Calls
   `env.deployer().update_current_contract_wasm(new_wasm_hash)`, which
   swaps the contract's executable code in place while preserving all
   existing storage. The old code never touches the `Version` key here.
2. **`migrate(from_version)`** — runs in the *newly installed* code (the
   upgrade from step 1 already took effect by the time this call executes).
   It reads the stored `Version`, checks it against the `from_version` the
   caller supplied and against the new code's `CONTRACT_VERSION`, performs
   whatever storage transformation that version transition requires, and
   writes the new `CONTRACT_VERSION` back.

These must be separate calls because a single transaction can't both
upgrade the code *and* have the new code's logic run against the
newly-upgraded state in a way the old code could statically know about.
The pattern shared by all three contracts:

```rust
pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) -> Result<(), Error> {
    require_admin(&env)?.require_auth();
    env.deployer().update_current_contract_wasm(new_wasm_hash);
    extend_instance_ttl(&env);
    Ok(())
}

pub fn migrate(env: Env, from_version: u32) -> Result<(), Error> {
    require_admin(&env)?.require_auth();

    let current_version = env.storage().instance().get::<_, u32>(&DataKey::Version).unwrap_or(0);
    if current_version == CONTRACT_VERSION {
        extend_instance_ttl(&env); // already migrated; idempotent no-op
        return Ok(());
    }
    if from_version == 0 {
        return Err(Error::InvalidVersion); // see "v0 contracts" below
    }
    if current_version != from_version || from_version >= CONTRACT_VERSION {
        return Err(Error::InvalidVersion);
    }

    env.storage().instance().set(&DataKey::Version, &CONTRACT_VERSION);
    extend_instance_ttl(&env);
    Ok(())
}
```

Operator checklist for an upgrade:

1. Build and deploy the new wasm (not installed as the live code yet).
2. Call `upgrade(new_wasm_hash)` against the *current* contract address.
3. Call `migrate(from_version)` against the same address — now running the
   new code — passing the version you expect the contract to currently be
   at.
4. Call `get_version()` to confirm it now reports the new `CONTRACT_VERSION`.
5. Resume normal operations (unpause first, if the contract was paused for
   the upgrade window).

`migrate` is idempotent: calling it again after a successful migration is a
harmless no-op (the `current_version == CONTRACT_VERSION` early return).

## Performing a v1-to-v2 migration

`CONTRACT_VERSION = 2` is the only version the current code will ever `set`,
and `migrate`'s current implementation accepts exactly `from_version = 1`
(the only value that is both `!= 0` and `< CONTRACT_VERSION`). Concretely:
a contract that was deployed and initialized back when `CONTRACT_VERSION`
was `1` can be upgraded to the current wasm and then migrated by calling
`migrate(1)`.

**Storage layout differences between v1 and v2:** there are none. The v1→v2
bump introduced the `Version`/versioning convention itself rather than
changing any existing struct's field layout — `migrate(1)` only needs to
write `Version = 2`; no stored `Escrow`, `Milestone`, `MaintenancePool`, or
`Deposit` record needs rewriting. This is why `migrate`'s body above has no
per-entry rewrite loop for the v1→v2 case. A future version bump that *does*
change a struct's layout should extend `migrate` with the actual record
walk/rewrite for that transition, following the "Migration Scenarios"
section of [`upgrade-storage-migration-design.md`](./upgrade-storage-migration-design.md).

### v0 contracts (pre-dating the `Version` key)

`migrate` explicitly rejects `from_version = 0`. A contract with no
`Version` key reads back as `0`, but it would be unsafe to let `migrate(0)`
silently stamp `Version = 2` without having actually verified or
transformed that contract's storage — it predates the versioning scheme
entirely, so there's no code-level guarantee its layout matches what v2
expects. If a genuinely pre-versioning (v0) contract needs upgrading, it
requires a hand-written, reviewed migration path specific to that
contract's actual stored data, not the generic `migrate` entrypoint.
