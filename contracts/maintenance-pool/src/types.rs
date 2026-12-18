use soroban_sdk::{contracttype, Address};

/// A recurring maintenance pool tied to a repository or org (identified by
/// an off-chain-assigned `pool_id`, e.g. a hash of "owner/repo"). Sponsors
/// can deposit into it repeatedly (recurring funding, not a single-issue
/// escrow); maintainers draw down rewards for ongoing maintenance work as
/// authorized by the backend oracle.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaintenancePool {
    pub token: Address,
    pub balance: i128,
    pub total_deposited: i128,
    pub total_withdrawn: i128,
    pub created_at: u64,
    pub deposit_count: u32,
    /// Timestamp of the most recent `withdraw` call (#42). Used to
    /// determine whether the inactivity window has elapsed for
    /// permissionless deposit reclaim.
    pub last_withdraw_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Deposit {
    pub sponsor: Address,
    pub amount: i128,
    /// Set when the deposit sub-record is first created, and **overwritten**
    /// on every subsequent top-up by the same sponsor (see `deposit` in
    /// lib.rs). The original deposit time is not preserved across top-ups.
    /// `reclaim_deposit` folds this into its inactivity-window check (via
    /// `last_pool_activity`), so topping up a deposit also resets that
    /// sponsor's reclaim clock.
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone)]
#[derive(mergefi_common::MergefiKeys)]
pub enum DataKey {
    Admin,
    Oracle,
    Recovery,
    Treasury,
    FeeBps,
    Paused,
    Version,
    Pool(u64),
    Deposit(u64, u32), // (pool_id, deposit_index)
    /// Per-call withdraw cap in basis points of pool balance (#815). When set,
    /// a single `withdraw` call cannot exceed `balance * cap_bps / 10_000`.
    WithdrawCapBps,
}
