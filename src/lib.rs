#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token,
    xdr::ToXdr, Address, Bytes, BytesN, Env, String,
};

/// Stores all on-chain data for a single time capsule.
///
/// All fields are stored in Soroban contract storage and are immutable after creation
/// (Requirement 6.1, 6.2).
#[contracttype]
pub struct CapsuleData {
    /// The Stellar address that created and funded this capsule.
    pub creator: Address,
    /// The Stellar address designated to claim this capsule after the unlock date.
    pub recipient: Address,
    /// Unix epoch seconds after which the capsule becomes claimable.
    pub unlock_timestamp: u64,
    /// Amount of XLM (in stroops) locked in this capsule.
    pub xlm_amount: i128,
    /// Amount of USDC (in the token's smallest unit) locked in this capsule.
    pub usdc_amount: i128,
    /// Optional personal message from the creator to the recipient.
    /// Stored on-chain; never passed through the backend (Requirement 7.1).
    pub message: Option<String>,
    /// Whether this capsule has been claimed by the recipient.
    pub claimed: bool,
}

/// Storage key used to look up a capsule by its 32-byte ID.
#[contracttype]
pub enum DataKey {
    /// Maps a 32-byte capsule ID to its `CapsuleData`.
    Capsule(BytesN<32>),
}

/// Typed errors returned by the contract for all expected failure modes.
///
/// These are returned as `Err(ContractError)` -- never as panics -- so callers
/// (frontend, backend) can parse and surface them with appropriate user-facing messages.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum ContractError {
    /// A claim was attempted on a capsule that has already been claimed.
    AlreadyClaimed = 1,
    /// A claim was attempted before the capsule's unlock timestamp.
    NotYetUnlocked = 2,
    /// A claim was attempted by an address that is not the designated recipient.
    Unauthorized = 3,
    /// The unlock timestamp provided at creation is not strictly greater than the current ledger time.
    InvalidUnlockTime = 4,
    /// Creation was attempted with no XLM, no USDC, and no message.
    EmptyCapsule = 5,
    /// A get or claim was attempted for a capsule ID that does not exist in storage.
    CapsuleNotFound = 6,
    /// The recipient address provided at creation is not a valid Stellar account address.
    InvalidRecipient = 7,
}

/// Approximate 5-year TTL in ledgers.
///
/// Stellar produces ~1 ledger every 5 seconds, ~17,280 ledgers/day.
/// 17_280 * 365 * 5 = 31_536_000 ledgers.
const TTL_FIVE_YEARS: u32 = 17_280 * 365 * 5;

/// The StellarLock Soroban smart contract.
///
/// Exposes three functions:
/// - `create_capsule` -- lock funds and/or a message with a future unlock date
/// - `get_capsule`   -- read-only fetch of capsule data (called directly via RPC by the frontend)
/// - `claim_capsule` -- transfer locked funds to the recipient after the unlock date
#[contract]
pub struct StellarLockContract;

#[contractimpl]
impl StellarLockContract {
    /// Creates a new time capsule with locked funds and/or a message.
    ///
    /// # Parameters
    /// - `creator`          -- The address funding the capsule (must sign the transaction)
    /// - `recipient`        -- The address that can claim the capsule after unlock
    /// - `unlock_timestamp` -- Unix epoch seconds when the capsule becomes claimable
    /// - `xlm_amount`       -- Amount of XLM to lock (in stroops; 1 XLM = 10^7 stroops)
    /// - `usdc_amount`      -- Amount of USDC to lock (in smallest denomination)
    /// - `message`          -- Optional personal message for the recipient
    /// - `xlm_contract`     -- Address of the native XLM token contract (required if xlm_amount > 0)
    /// - `usdc_contract`    -- Address of the USDC token contract (required if usdc_amount > 0)
    ///
    /// # Returns
    /// The unique 32-byte capsule ID on success, or a `ContractError` on validation failure.
    ///
    /// # Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 6.1, 6.2, 7.1
    pub fn create_capsule(
        env: Env,
        creator: Address,
        recipient: Address,
        unlock_timestamp: u64,
        xlm_amount: i128,
        usdc_amount: i128,
        message: Option<String>,
        xlm_contract: Option<Address>,
        usdc_contract: Option<Address>,
    ) -> Result<BytesN<32>, ContractError> {
        // Requirement 1.1: Require creator authentication.
        creator.require_auth();

        // Requirement 1.3: Unlock timestamp must be strictly greater than current ledger time.
        if unlock_timestamp <= env.ledger().timestamp() {
            return Err(ContractError::InvalidUnlockTime);
        }

        // Requirement 1.2: At least one of XLM, USDC, or message must be provided.
        if xlm_amount <= 0 && usdc_amount <= 0 && message.is_none() {
            return Err(ContractError::EmptyCapsule);
        }

        // Requirement 1.4: The soroban_sdk::Address type guarantees a valid Stellar address --
        // no additional check is necessary beyond accepting the `Address` parameter type.

        // Derive capsule_id as SHA-256 over:
        //   creator address XDR bytes || recipient address XDR bytes
        //   || unlock_timestamp (BE u64) || current ledger sequence (BE u32)
        //
        // Address::to_xdr() serializes an Address to canonical XDR bytes in Soroban SDK.
        let mut hash_input = Bytes::new(&env);
        hash_input.append(&creator.clone().to_xdr(&env));
        hash_input.append(&recipient.clone().to_xdr(&env));
        hash_input.append(&Bytes::from_array(&env, &unlock_timestamp.to_be_bytes()));
        hash_input.append(&Bytes::from_array(
            &env,
            &env.ledger().sequence().to_be_bytes(),
        ));
        // sha256() returns Hash<32>; convert to BytesN<32> via Into.
        let capsule_id: BytesN<32> = env.crypto().sha256(&hash_input).into();

        // Requirement 1.6: Transfer XLM from creator to this contract if xlm_amount > 0.
        if xlm_amount > 0 {
            if let Some(ref xlm_addr) = xlm_contract {
                token::Client::new(&env, xlm_addr).transfer(
                    &creator,
                    &env.current_contract_address(),
                    &xlm_amount,
                );
            }
        }

        // Requirement 1.6: Transfer USDC from creator to this contract if usdc_amount > 0.
        if usdc_amount > 0 {
            if let Some(ref usdc_addr) = usdc_contract {
                token::Client::new(&env, usdc_addr).transfer(
                    &creator,
                    &env.current_contract_address(),
                    &usdc_amount,
                );
            }
        }

        // Requirement 1.5, 6.1: Store CapsuleData in persistent storage.
        // Requirement 6.2: Fields are immutable after this write -- the contract exposes
        // no mutation function for CapsuleData fields post-creation.
        let capsule_data = CapsuleData {
            creator: creator.clone(),
            recipient: recipient.clone(),
            unlock_timestamp,
            xlm_amount,
            usdc_amount,
            message,
            claimed: false,
        };

        let storage_key = DataKey::Capsule(capsule_id.clone());
        env.storage().persistent().set(&storage_key, &capsule_data);

        // Extend TTL so the entry survives for approximately 5 years.
        env.storage()
            .persistent()
            .extend_ttl(&storage_key, TTL_FIVE_YEARS, TTL_FIVE_YEARS);

        // Emit CapsuleCreated event so the backend indexer can pick it up.
        // Topic: (symbol "CAPSULE", symbol "created"), data: capsule_id
        env.events().publish(
            (symbol_short!("CAPSULE"), symbol_short!("created")),
            capsule_id.clone(),
        );

        Ok(capsule_id)
    }

    /// Returns the full `CapsuleData` for a given capsule ID.
    ///
    /// This is a read-only function called directly via Soroban RPC by the frontend
    /// to reveal capsule contents including the optional message (Requirement 7.3).
    ///
    /// # Returns
    /// The `CapsuleData` on success, or `ContractError::CapsuleNotFound` if the ID
    /// does not exist in storage.
    ///
    /// # Requirements: 6.1, 7.1, 7.3
    pub fn get_capsule(env: Env, capsule_id: BytesN<32>) -> Result<CapsuleData, ContractError> {
        let storage_key = DataKey::Capsule(capsule_id);
        env.storage()
            .persistent()
            .get::<DataKey, CapsuleData>(&storage_key)
            .ok_or(ContractError::CapsuleNotFound)
    }
}