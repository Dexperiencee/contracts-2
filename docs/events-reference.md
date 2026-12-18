# Contract Event Reference

Every `#[contractevent]` struct emitted by the `escrow`, `milestones`, and
`maintenance-pool` contracts, with its topic fields, non-topic (data) fields,
and the entrypoint(s) that emit it. Fields marked `#[topic]` in the source
are indexed as event topics; the rest are carried in the event's data
payload.

This is a reference for backend integrators indexing contract events; it does
not replace reading the source for exact types for each field.

## Escrow (`contracts/escrow/src/lib.rs`)

| Event | Topic fields | Data fields | Emitted by |
|---|---|---|---|
| `ContractInitialized` | `admin`, `oracle` | `treasury`, `fee_bps`, `max_sponsors`, `recovery` | `initialize` |
| `EscrowFunded` | `issue_id`, `sponsor` | `token`, `amount`, `deadline`, `target` | `fund` |
| `EscrowContributed` | `issue_id`, `sponsor` | `amount`, `total_amount` | `contribute` |
| `EscrowReleased` | `issue_id` | `amount`, `fee`, `treasury` | `release` |
| `EscrowPaidTo` | `issue_id`, `recipient` | `amount` | `release` (once per recipient, before `EscrowReleased`) |
| `EscrowRefunded` | `issue_id` | `amount` | `refund` |
| `EscrowRefundPaid` | `issue_id`, `sponsor` | `amount` | `refund` (once per sponsor, before `EscrowRefunded`) |
| `EscrowDeadlineExtended` | `issue_id` | `old_deadline`, `new_deadline` | `extend_deadline` |
| `EscrowKeptAlive` | `issue_id` | — | `keep_alive` |
| `ContractPaused` | `admin` | — | `pause` |
| `ContractUnpaused` | `admin` | — | `unpause` |
| `AdminChanged` | `old_admin`, `new_admin` | — | `set_admin` |
| `AdminRecovered` | `recovery`, `new_admin` | — | `recover_admin` |
| `OracleChanged` | `old_oracle`, `new_oracle` | — | `set_oracle` |
| `ContractUpgraded` | `admin` | `wasm_hash`, `version` | `upgrade` |
| `TreasuryChanged` | `old_treasury`, `new_treasury` | — | `set_treasury` |
| `FeeBpsChanged` | `admin` | `old_fee_bps`, `new_fee_bps` | `set_fee_bps` |

## Maintenance Pool (`contracts/maintenance-pool/src/events.rs`)

| Event | Topic fields | Data fields | Emitted by |
|---|---|---|---|
| `ContractInitialized` | `admin`, `oracle` | `treasury`, `fee_bps`, `recovery` | `initialize` |
| `PoolCreated` | `pool_id`, `sponsor` | `token`, `created_at`, `creator` | `create_pool`; also `deposit` when it implicitly creates a new pool |
| `PoolDeposited` | `pool_id`, `sponsor` | `token`, `amount`, `balance` | `deposit` |
| `PoolWithdrawn` | `pool_id` | `amount`, `fee`, `treasury` | `withdraw` |
| `PoolPaidTo` | `pool_id`, `recipient` | `amount` | `withdraw` (once per recipient, before `PoolWithdrawn`) |
| `DepositReclaimed` | `pool_id`, `sponsor` | `deposit_index`, `amount` | `reclaim_deposit` |
| `PoolSwept` | `pool_id`, `recipient` | `token`, `amount` | `sweep` |
| `PoolKeptAlive` | `pool_id` | — | `keep_alive` |
| `ContractPaused` | `admin` | — | `pause` |
| `ContractUnpaused` | `admin` | — | `unpause` |
| `AdminChanged` | `old_admin`, `new_admin` | — | `set_admin` |
| `AdminRecovered` | `recovery`, `new_admin` | — | `recover_admin` |
| `OracleChanged` | `old_oracle`, `new_oracle` | — | `set_oracle` |
| `TreasuryChanged` | `old_treasury`, `new_treasury` | — | `set_treasury` |
| `FeeBpsChanged` | `admin` | `old_fee_bps`, `new_fee_bps` | `set_fee_bps` |
| `ContractUpgraded` | `admin` | `wasm_hash`, `version` | `upgrade` |

Note: `set_withdraw_cap` does not currently emit a dedicated event; the
updated cap can be read back via the contract's view functions.

## Milestones (`contracts/milestones/src/lib.rs`)

| Event | Topic fields | Data fields | Emitted by |
|---|---|---|---|
| `ContractInitialized` | `admin`, `oracle` | `treasury`, `fee_bps`, `max_sponsors`, `recovery` | `initialize` |
| `MilestoneCreated` | `milestone_id`, `sponsor` | `token`, `amount`, `deadline` | `create_milestone` |
| `MilestoneContributed` | `milestone_id`, `sponsor` | `amount`, `total_budget` | `contribute` |
| `MilestoneAllocated` | `milestone_id`, `issue_id` | `amount` | `allocate` |
| `MilestoneDeallocated` | `milestone_id`, `issue_id` | `amount` | `deallocate` |
| `IssueReleased` | `milestone_id`, `issue_id` | `amount`, `fee`, `treasury` | `release_issue` |
| `IssuePaidTo` | `milestone_id`, `issue_id` | `recipient`, `amount` | `release_issue` (once per recipient, before `IssueReleased`) |
| `MilestoneCancelled` | `milestone_id` | `refunded_amount`, `permissionless` | `cancel_milestone`, `cancel_milestone_after_deadline` |
| `MilestoneRefundPaid` | `milestone_id`, `sponsor` | `amount` | `cancel_milestone`, `cancel_milestone_after_deadline` (once per sponsor with unspent budget) |
| `MilestoneKeptAlive` | `milestone_id` | — | `keep_alive` |
| `ContractPaused` | `admin` | — | `pause` |
| `ContractUnpaused` | `admin` | — | `unpause` |
| `AdminChanged` | `old_admin`, `new_admin` | — | `set_admin` |
| `AdminRecovered` | `recovery`, `new_admin` | — | `recover_admin` |
| `OracleChanged` | `old_oracle`, `new_oracle` | — | `set_oracle` |
| `TreasuryChanged` | `old_treasury`, `new_treasury` | — | `set_treasury` |
| `FeeBpsChanged` | `admin` | `old_fee_bps`, `new_fee_bps` | `set_fee_bps` |
| `ContractUpgraded` | `admin` | `wasm_hash`, `version` | `upgrade` |
# Contract event reference

Every `#[contractevent]` struct defined across the three contracts
(`mergefi-escrow`, `mergefi-milestones`, `mergefi-maintenance-pool`), with
its topic fields (indexed, used for filtering), non-topic fields (event
body data), and the entrypoint(s) that emit it. Extracted from each
contract's event definitions (`contracts/escrow/src/lib.rs`,
`contracts/milestones/src/lib.rs`, `contracts/maintenance-pool/src/events.rs`)
so backend integrators don't have to read the Rust source to find this.

All three contracts additionally share the same shape for the
admin/role/lifecycle events (`ContractPaused`, `ContractUnpaused`,
`AdminChanged`, `AdminRecovered`, `OracleChanged`, `TreasuryChanged`,
`FeeBpsChanged`, `ContractUpgraded`) — listed once per contract below since
each contract emits its own copy.

## `mergefi-escrow`

| Event | Topic fields | Other fields | Emitted by |
|---|---|---|---|
| `ContractInitialized` | `admin: Address`, `oracle: Address` | `treasury: Address`, `fee_bps: u32`, `max_sponsors: u32`, `recovery: Option<Address>` | `initialize` |
| `EscrowFunded` | `issue_id: u64`, `sponsor: Address` | `token: Address`, `amount: i128`, `deadline: u64`, `target: Option<i128>` | `fund` |
| `EscrowContributed` | `issue_id: u64`, `sponsor: Address` | `amount: i128`, `total_amount: i128` | `contribute` |
| `EscrowReleased` | `issue_id: u64` | `amount: i128`, `fee: i128`, `treasury: Address` | `release` |
| `EscrowPaidTo` | `issue_id: u64`, `recipient: Address` | `amount: i128` | `release` |
| `EscrowRefunded` | `issue_id: u64` | `amount: i128` | `refund` |
| `EscrowRefundPaid` | `issue_id: u64`, `sponsor: Address` | `amount: i128` | `refund` |
| `EscrowDeadlineExtended` | `issue_id: u64` | `old_deadline: u64`, `new_deadline: u64` | `extend_deadline` |
| `EscrowKeptAlive` | `issue_id: u64` | — | `keep_alive` |
| `ContractPaused` | `admin: Address` | — | `pause` |
| `ContractUnpaused` | `admin: Address` | — | `unpause` |
| `AdminChanged` | `old_admin: Address`, `new_admin: Address` | — | `set_admin` |
| `AdminRecovered` | `recovery: Address`, `new_admin: Address` | — | `recover_admin` |
| `OracleChanged` | `old_oracle: Address`, `new_oracle: Address` | — | `set_oracle` |
| `TreasuryChanged` | `old_treasury: Address`, `new_treasury: Address` | — | `set_treasury` |
| `FeeBpsChanged` | `admin: Address` | `old_fee_bps: u32`, `new_fee_bps: u32` | `set_fee_bps` |
| `ContractUpgraded` | `admin: Address` | `wasm_hash: BytesN<32>`, `version: u32` | `upgrade` |

`release` publishes both `EscrowReleased` (aggregate) and `EscrowPaidTo`
(per-recipient); `refund` likewise publishes both `EscrowRefunded`
(aggregate) and `EscrowRefundPaid` (per-sponsor).

## `mergefi-milestones`

| Event | Topic fields | Other fields | Emitted by |
|---|---|---|---|
| `ContractInitialized` | `admin: Address`, `oracle: Address` | `treasury: Address`, `fee_bps: u32`, `max_sponsors: u32`, `recovery: Option<Address>` | `initialize` |
| `MilestoneCreated` | `milestone_id: u64`, `sponsor: Address` | `token: Address`, `amount: i128`, `deadline: u64` | `create_milestone` |
| `MilestoneContributed` | `milestone_id: u64`, `sponsor: Address` | `amount: i128`, `total_budget: i128` | `contribute` |
| `MilestoneAllocated` | `milestone_id: u64`, `issue_id: u64` | `amount: i128` | `allocate` |
| `MilestoneDeallocated` | `milestone_id: u64`, `issue_id: u64` | `amount: i128` | `deallocate` |
| `IssueReleased` | `milestone_id: u64`, `issue_id: u64` | `amount: i128`, `fee: i128`, `treasury: Address` | `release_issue` |
| `IssuePaidTo` | `milestone_id: u64`, `issue_id: u64` | `recipient: Address`, `amount: i128` | `release_issue` |
| `MilestoneCancelled` | `milestone_id: u64` | `refunded_amount: i128`, `permissionless: bool` | `cancel_milestone`, `cancel_milestone_after_deadline` |
| `MilestoneRefundPaid` | `milestone_id: u64`, `sponsor: Address` | `amount: i128` | `cancel_milestone`, `deallocate`, `cancel_milestone_after_deadline` (all via the shared `refund_remaining_budget` helper) |
| `MilestoneKeptAlive` | `milestone_id: u64` | — | `keep_alive` |
| `ContractPaused` | `admin: Address` | — | `pause` |
| `ContractUnpaused` | `admin: Address` | — | `unpause` |
| `AdminChanged` | `old_admin: Address`, `new_admin: Address` | — | `set_admin` |
| `AdminRecovered` | `recovery: Address`, `new_admin: Address` | — | `recover_admin` |
| `OracleChanged` | `old_oracle: Address`, `new_oracle: Address` | — | `set_oracle` |
| `TreasuryChanged` | `old_treasury: Address`, `new_treasury: Address` | — | `set_treasury` |
| `FeeBpsChanged` | `admin: Address` | `old_fee_bps: u32`, `new_fee_bps: u32` | `set_fee_bps` |
| `ContractUpgraded` | `admin: Address` | `wasm_hash: BytesN<32>`, `version: u32` | `upgrade` |

## `mergefi-maintenance-pool`

| Event | Topic fields | Other fields | Emitted by |
|---|---|---|---|
| `ContractInitialized` | `admin: Address`, `oracle: Address` | `treasury: Address`, `fee_bps: u32`, `recovery: Option<Address>` | `initialize` |
| `PoolCreated` | `pool_id: u64`, `sponsor: Address` | `token: Address`, `created_at: u64`, `creator: Address` | `create_pool`, `deposit` (when `deposit` implicitly creates a new pool) |
| `PoolDeposited` | `pool_id: u64`, `sponsor: Address` | `token: Address`, `amount: i128`, `balance: i128` | `deposit` |
| `PoolWithdrawn` | `pool_id: u64` | `amount: i128`, `fee: i128`, `treasury: Address` | `withdraw` |
| `PoolPaidTo` | `pool_id: u64`, `recipient: Address` | `amount: i128` | `withdraw` |
| `DepositReclaimed` | `pool_id: u64`, `sponsor: Address` | `deposit_index: u32`, `amount: i128` | `reclaim_deposit` |
| `PoolSwept` | `pool_id: u64`, `recipient: Address` | `token: Address`, `amount: i128` | `sweep` |
| `PoolKeptAlive` | `pool_id: u64` | — | `keep_alive` |
| `ContractPaused` | `admin: Address` | — | `pause` |
| `ContractUnpaused` | `admin: Address` | — | `unpause` |
| `AdminChanged` | `old_admin: Address`, `new_admin: Address` | — | `set_admin` |
| `AdminRecovered` | `recovery: Address`, `new_admin: Address` | — | `recover_admin` |
| `OracleChanged` | `old_oracle: Address`, `new_oracle: Address` | — | `set_oracle` |
| `TreasuryChanged` | `old_treasury: Address`, `new_treasury: Address` | — | `set_treasury` |
| `FeeBpsChanged` | `admin: Address` | `old_fee_bps: u32`, `new_fee_bps: u32` | `set_fee_bps` |
| `ContractUpgraded` | `admin: Address` | `wasm_hash: BytesN<32>`, `version: u32` | `upgrade` |

`withdraw` publishes both `PoolWithdrawn` (aggregate, including the fee
taken) and `PoolPaidTo` (the net amount actually sent to the recipient).
