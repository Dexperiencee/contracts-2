# mergefi-common

Shared utilities used by the `escrow`, `milestones`, and `maintenance-pool`
contracts: storage key traits, TTL extension helpers, fee validation, and
payout splitting logic.

## `measure_transfer_delta`

Use `measure_transfer_delta` to wrap any user-initiated deposit — a transfer
*into* the contract that immediately credits an internal balance (escrow
funding, milestone funding, maintenance-pool `deposit`) — and use its
returned value, not the caller-supplied `amount`, for bookkeeping. It queries
the contract's actual token balance before and after the transfer, so it
protects against fee-on-transfer and rebasing tokens misreporting how much
the contract actually received.

It does **not** apply to outbound recovery functions like
maintenance-pool's `sweep`, which compute a surplus directly as
`actual_token_balance - internal_balance` rather than measuring a transfer's
before/after delta.

See the function's doc comment in `src/lib.rs` for the full edge-case
handling (zero vs. negative delta).
# `mergefi-common`

Shared helpers used by all three contract crates (`mergefi-escrow`,
`mergefi-milestones`, `mergefi-maintenance-pool`): admin/oracle/treasury/fee
storage accessors, TTL extension helpers, fee-change and self-address
validation, and the split/fuzz test utilities. See `src/lib.rs` for the full
list of doc-commented items.

## `measure_transfer_delta`

Any entrypoint that pulls tokens from a user and records the amount
on-chain (`fund`, `contribute`, `deposit`, ...) should wrap that transfer in
`measure_transfer_delta` rather than trusting the caller-supplied amount,
so a fee-on-transfer or rebasing token can't desync on-chain bookkeeping
from the contract's real balance. Outbound-only paths that compute their
own amount from a direct balance read (e.g. maintenance-pool's `sweep`)
don't need it. See the function's doc comment in `src/lib.rs` for the full
signature and how to handle its signed return value (negative vs. zero vs.
partial delta).
