#![no_std]
#![warn(missing_docs)]

//! MergeFi common utilities shared across all contracts.
//!
//! Provides storage key traits, TTL extension helpers, fee validation,
//! and payout splitting logic used by the escrow, milestones, and
//! maintenance-pool contracts.

use soroban_sdk::{token, Address, Env, IntoVal, Val};

// Re-export the derive macro
pub use mergefi_common_macros::MergefiKeys;

mod split;
pub use split::{compute_split, sort_remainders_desc, Payouts, SplitError};

#[cfg(test)]
mod test_fuzz;

/// Maximum accepted per-contract sponsor cap. This keeps contributor loops
/// within a predictable resource budget even when deployments customize it.
pub const MAX_SPONSORS_LIMIT: u32 = 50;

/// Trait to identify the Admin key for a contract's DataKey enum.
pub trait AdminKey {
    /// Returns the storage key for the admin address.
    fn admin_key() -> Self;
}

/// Returns the admin address stored in instance storage, or `None` if not initialized.
pub fn require_admin<K>(env: &Env) -> Option<Address>
where
    K: AdminKey + IntoVal<Env, Val>,
{
    env.storage().instance().get(&K::admin_key())
}

/// Trait to identify the Oracle key for a contract's DataKey enum.
/// Oracle is authorized for routine operations like release/withdraw.
pub trait OracleKey {
    /// Returns the storage key for the oracle address.
    fn oracle_key() -> Self;
}

/// Returns the oracle address stored in instance storage, or `None` if not initialized.
pub fn require_oracle<K>(env: &Env) -> Option<Address>
where
    K: OracleKey + IntoVal<Env, Val>,
{
    env.storage().instance().get(&K::oracle_key())
}

/// Trait to identify the Treasury key for a contract's DataKey enum.
pub trait TreasuryKey {
    /// Returns the storage key for the treasury address.
    fn treasury_key() -> Self;
}

/// Returns the treasury address stored in instance storage, or `None` if not initialized.
pub fn require_treasury<K>(env: &Env) -> Option<Address>
where
    K: TreasuryKey + IntoVal<Env, Val>,
{
    env.storage().instance().get(&K::treasury_key())
}

/// Trait to identify the FeeBps key for a contract's DataKey enum.
pub trait FeeBpsKey {
    /// Returns the storage key for the fee basis points value.
    fn fee_bps_key() -> Self;
}

/// Returns the fee basis points stored in instance storage, or `None` if not initialized.
pub fn get_fee_bps<K>(env: &Env) -> Option<u32>
where
    K: FeeBpsKey + IntoVal<Env, Val>,
{
    env.storage().instance().get(&K::fee_bps_key())
}
/// Shared denominators and defaults used across multiple contracts.
pub const BPS_DENOMINATOR: i128 = 10_000;

/// Maximum number of distinct contributors allowed per escrow or milestone.
pub const MAX_SPONSORS: u32 = 20;

/// Maximum number of recipients allowed in a payout split.
pub const MAX_RECIPIENTS: u32 = 20;

/// Maximum number of issue allocations per milestone (#797).
/// A milestone whose `allocations` Map reaches this limit rejects further
/// `allocate` calls with `TooManyAllocations`, keeping the per-record
/// footprint bounded regardless of remaining_budget.
pub const MAX_ALLOCATIONS: u32 = 100;

/// Maximum allowed single-step fee change (basis points) - Issue #20
/// Prevents accidental or malicious fee spikes (e.g., 2.5% to 99%)
pub const MAX_FEE_CHANGE_BPS: u32 = 500; // 5% maximum change per call

/// Maximum allowed protocol fee (basis points) - 10% ceiling
/// Prevents fee from reaching 100% through repeated ratcheting.
/// Combined with MAX_FEE_CHANGE_BPS, this ensures fees remain reasonable:
/// - Step limit prevents accidental spikes
/// - Ceiling prevents malicious ratcheting to 100%
pub const MAX_FEE_BPS: u32 = 1000; // 10% maximum fee

/// Error from [`validate_fee_change`]. Deliberately small and generic — map
/// it to whichever `InvalidFee`-shaped variant your contract's own `Error`
/// enum already has, e.g. `validate_fee_change(..).map_err(|_| Error::InvalidFee)?`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeeChangeError {
    /// `new_fee` exceeds `BPS_DENOMINATOR` (10000 = 100%).
    InvalidFee,
}

/// Validates a fee change is within acceptable bounds (Issue #20).
/// Ensures new fee is valid (≤10% ceiling) and change is ≤5% to prevent spikes.
pub fn validate_fee_change(old_fee: u32, new_fee: u32) -> Result<(), FeeChangeError> {
    // Check against hard ceiling first
    if new_fee > MAX_FEE_BPS {
        return Err(FeeChangeError::InvalidFee);
    }

    // Also validate it doesn't exceed 100% (belt and suspenders)
    if new_fee as i128 > BPS_DENOMINATOR {
        return Err(FeeChangeError::InvalidFee);
    }

    // Check step size to prevent accidental spikes
    let delta = new_fee.abs_diff(old_fee);
    if delta > MAX_FEE_CHANGE_BPS {
        return Err(FeeChangeError::InvalidFee);
    }

    Ok(())
}

/// Error from [`reject_self_address`]. Like [`FeeChangeError`] it is
/// deliberately generic — map it to the contract's own `Error` variant, e.g.
/// `reject_self_address(&env, &treasury).map_err(|_| Error::InvalidTreasury)?`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelfAddressError {
    /// The address equals the calling contract's own address.
    SelfAddress,
}

/// Rejects `addr` if it is the current contract's own address (#1028).
///
/// Routing funds (treasury fees, sweeps, …) back to the contract itself is
/// at best a no-op and at worst corrupts its accounting, so every
/// treasury/recipient input must go through this check.
pub fn reject_self_address(env: &Env, addr: &Address) -> Result<(), SelfAddressError> {
    if *addr == env.current_contract_address() {
        return Err(SelfAddressError::SelfAddress);
    }
    Ok(())
}

/// Flat `extend_to` target for persistent storage: ~500 000 ledgers ≈ 29 days
/// at Stellar's approximate 5-second ledger-close time.  Used by both
/// `extend_ttl` (the fixed bump) and `extend_ttl_for_target` (the deadline-
/// scaled bump's minimum), so tuning this one constant keeps both helpers in
/// sync (#826).
pub const PERSISTENT_TTL_EXTEND_TO: u32 = 500_000;

/// Extends the persistent storage TTL using fixed thresholds.
///
/// At ~5 seconds per ledger close (Stellar testnet/mainnet average, see `APPROX_SECONDS_PER_LEDGER`):
/// - `threshold = 100_000` ledgers corresponds to ~500,000 seconds (~5.78 days).
///   Extension is only performed if remaining TTL is below this threshold.
/// - `extend_to = PERSISTENT_TTL_EXTEND_TO` ledgers (~28.93 days of runway).
///   When triggered, TTL is extended to approximately 29 days of runway.
pub fn extend_ttl<K>(env: &Env, key: &K)
where
    K: IntoVal<Env, Val>,
{
    env.storage()
        .persistent()
        .extend_ttl(key, 100_000, PERSISTENT_TTL_EXTEND_TO);
    env.storage()
        .persistent()
        .extend_ttl(key, PERSISTENT_TTL_THRESHOLD, PERSISTENT_TTL_EXTEND_TO);
}

/// Stellar's approximate ledger close time, used to convert a duration into
/// an approximate ledger count. Not a protocol constant — the network's
/// actual average could drift — but the order of magnitude is what matters
/// here, not sub-day precision. See `extend_ttl_for_target`'s docs.
///
/// **This constant must be rounded DOWN from the real close time (≈5.5–6 s).**
/// `extend_ttl_for_target` divides by it, so a smaller divisor yields a larger
/// ledger count — an over-estimate — which is the safe side: the entry lives
/// slightly longer than needed. A value *above* the real close time would
/// under-estimate ledger counts and allow entries to archive before their
/// deadlines with no visible symptom until a refund or reclaim fails.
const APPROX_SECONDS_PER_LEDGER: u64 = 5;

/// ~5.8 days of remaining lifetime at the approximate 5-second ledger close time.
const PERSISTENT_TTL_THRESHOLD: u32 = 100_000;
/// ~5.8 days of remaining instance-storage lifetime at ~5 seconds per ledger.
const INSTANCE_TTL_THRESHOLD: u32 = 100_000;
/// ~29 days of instance-storage lifetime at ~5 seconds per ledger.
const INSTANCE_TTL_EXTEND_TO: u32 = 500_000;

/// Extends the contract instance-storage TTL using the same threshold and
/// target as persistent entries. At the approximate 5-second ledger close
/// time, these values represent ~5.8 days and ~29 days, respectively.
pub fn extend_instance_ttl(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_TTL_THRESHOLD, INSTANCE_TTL_EXTEND_TO);
}

/// Measures the actual balance delta from a token transfer operation,
/// protecting against fee-on-transfer tokens, rebasing tokens, and malicious
/// token contracts (Issue #3).
///
/// Instead of trusting the caller-supplied `amount`, this queries the
/// contract's actual token balance before and after the transfer and returns
/// the real delta. This prevents accounting desync where internal bookkeeping
/// (escrow.amount, milestone.remaining_budget) diverges from the contract's
/// actual holdings.
///
/// # When to use this
///
/// Wrap any user-initiated deposit — a transfer *into* the contract that
/// immediately credits an internal balance (escrow funding, milestone
/// funding, maintenance-pool `deposit`) — in `measure_transfer_delta` and use
/// the returned value, not the caller-supplied `amount`, for bookkeeping.
/// Any token the contract accepts from an external party could in principle
/// be fee-on-transfer or rebasing, so this applies regardless of which token
/// is configured for a given pool/escrow/milestone.
///
/// # Edge cases
///
/// * **Zero delta** — a legitimately zero `amount` requested by the caller.
///   Callers should treat this as `Error::InvalidAmount` (or equivalent): the
///   deposit itself was invalid, not the transfer mechanics.
/// * **Negative delta** — a deflationary / fee-on-transfer token reduced the
///   contract's balance even though tokens were nominally sent *in*. Callers
///   must reject this distinctly (e.g. `Error::DeflationaryTransfer`) rather
///   than collapsing it into the zero-amount case; doing so previously made
///   both situations indistinguishable (#830).
///
/// # Why `sweep` does not use this
///
/// `sweep`-style functions (e.g. maintenance-pool's `sweep`) are not wrapping
/// a single transfer whose before/after delta needs measuring — they compute
/// a surplus as `actual_token_balance - internal_balance` and move *out*
/// exactly that surplus. There is no caller-supplied `amount` to validate
/// against, so `measure_transfer_delta`'s before/after comparison doesn't
/// apply; the balance query it would perform is already being done directly.
/// Wrap any *inbound* transfer that is user-initiated and whose amount then
/// feeds into on-chain bookkeeping — e.g. `fund`/`contribute`/`deposit`
/// pulling tokens from a sponsor. Outbound-only paths like `sweep` don't
/// need it: `sweep` already reads the contract's token balance directly to
/// compute the surplus it is sending out, so there is no caller-supplied
/// inbound `amount` to reconcile against actual receipt in the first place.
///
/// # Edge cases
///
/// The returned delta is signed and callers must branch on it:
/// - **Negative** (`balance_after < balance_before`): a deflationary /
///   fee-on-transfer token took a cut from a transfer that should have
///   landed in full. Callers map this to a dedicated error (e.g.
///   `Error::DeflationaryTransfer`), not to "received 0".
/// - **Zero**: either `amount` was `0` or the transfer otherwise moved
///   nothing. Callers map this to their usual `Error::InvalidAmount`, kept
///   distinct from the negative case above (previously both collapsed into
///   the same saturated-at-0 result, issue #830).
/// - **Positive but less than the requested `amount`**: the normal
///   fee-on-transfer case; callers use the actual delta for bookkeeping
///   instead of the requested `amount`.
///
/// # Example
/// ```ignore
/// let actual_received = measure_transfer_delta(
///     &env,
///     &token,
///     &env.current_contract_address(),
///     || {
///         token_client.transfer(&sponsor, &env.current_contract_address(), &amount);
///     },
/// );
/// // Use actual_received for bookkeeping instead of amount
/// ```
pub fn measure_transfer_delta<F>(
    env: &Env,
    token: &Address,
    contract_addr: &Address,
    operation: F,
) -> i128
where
    F: FnOnce(),
{
    let token_client = token::Client::new(env, token);
    let balance_before = token_client.balance(contract_addr);
    operation();
    let balance_after = token_client.balance(contract_addr);
    // Return the true signed delta. A deflationary / fee-on-transfer token can
    // leave `balance_after < balance_before` (negative delta). Callers must
    // distinguish that case (Error::DeflationaryTransfer) from a legitimately
    // zero amount (Error::InvalidAmount). Previously this saturated at 0, which
    // collapsed both situations into the same error (#830).
    balance_after - balance_before
}

/// Extends a persistent entry's TTL to (approximately) survive until
/// `target_timestamp`, not just the fixed ~29-day (`500_000`-ledger) bump
/// `extend_ttl` always applies regardless of context.
///
/// `extend_ttl`'s flat bump creates a real gap wherever a caller can push a
/// domain deadline arbitrarily far into the future (e.g. escrow's
/// `extend_deadline`): the *deadline* moves, but the record's actual
/// on-chain survivability doesn't move with it, so a far-future deadline
/// silently buys nothing beyond the same ~29 days every other call gets
/// (MergeFi/contracts#56).
///
/// This converts `target_timestamp - now` into an approximate ledger count
/// at `APPROX_SECONDS_PER_LEDGER` and extends to that many ledgers, capped
/// at `env.ledger().max_live_until_ledger()` — Soroban's actual, real-time-
/// queryable ceiling on a persistent entry's TTL (~1 year on a network
/// configured like this SDK's own test defaults). A `target_timestamp` at or
/// before `now`, or one so far out it would resolve to fewer ledgers than
/// the existing flat bump, still gets at least that flat bump — this only
/// ever extends *further* than `extend_ttl` would, never less.
///
/// Even at the network's actual TTL ceiling, a sufficiently far-future
/// `target_timestamp` (e.g. multiple years out) still can't be fully
/// covered by a single call — nothing can, that ceiling is a real Soroban
/// limit, not an implementation shortcut. A permissionless "keep alive"
/// entry point that re-calls this periodically is the intended mitigation
/// for that residual gap; see `escrow::keep_alive`.
pub fn extend_ttl_for_target<K>(env: &Env, key: &K, target_timestamp: u64)
where
    K: IntoVal<Env, Val>,
{
    let now = env.ledger().timestamp();
    let seconds_until_target = target_timestamp.saturating_sub(now);
    let ledgers_until_target = seconds_until_target / APPROX_SECONDS_PER_LEDGER;

    let current_sequence = env.ledger().sequence() as u64;
    let max_extend_to =
        (env.ledger().max_live_until_ledger() as u64).saturating_sub(current_sequence);

    // Baseline mirrors extend_ttl's own extend_to via the shared constant —
    // never do worse than the flat bump every other call site still gets (#826).
    let extend_to = ledgers_until_target
        .max(PERSISTENT_TTL_EXTEND_TO as u64)
        .min(max_extend_to);
    let extend_to = u32::try_from(extend_to).unwrap_or(u32::MAX);

    // threshold == extend_to: "ensure at least extend_to ledgers remain,"
    // rather than extend_ttl's "only bother once within threshold of
    // expiring" — a caller invoking this because a far-future target just
    // changed wants the TTL to reflect that immediately, not on a delay.
    env.storage()
        .persistent()
        .extend_ttl(key, extend_to, extend_to);
}
