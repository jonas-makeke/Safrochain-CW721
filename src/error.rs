use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("{0}")]
    Cw721(#[from] cw721::error::Cw721ContractError),

    #[error("Unauthorized")]
    Unauthorized {},

    #[error("NFT already exists")]
    NftAlreadyExists {},

    #[error("NFT not found")]
    NftNotFound {},

    #[error("Invalid price")]
    InvalidPrice {},

    #[error("Price overflow")]
    PriceOverflow {},

    #[error("Invalid owner")]
    InvalidOwner {},
}
