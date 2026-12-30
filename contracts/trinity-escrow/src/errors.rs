use soroban_sdk::contracterror;

/// Contract-wide error codes with stable meanings.
///
/// Codes are grouped by domain and must remain stable once published:
/// - 1xx: initialization / lifecycle
/// - 2xx: authorization
/// - 3xx: validation / input
/// - 4xx: state / funds
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    // Initialization / lifecycle (1xx)
    NotInitialized = 100,
    AlreadyInitialized = 101,

    // Authorization (2xx)
    Unauthorized = 200,

    // Validation / input (3xx)
    InvalidAmount = 300,
    InvalidConfiguration = 301,
    InvalidAddress = 302,
    InvalidAsset = 303,
    InvalidMilestone = 304,
    TooManyMilestones = 305,
    MetadataTooLarge = 306,

    // State / funds (4xx)
    InvalidState = 400,
    InsufficientFunds = 401,
}
