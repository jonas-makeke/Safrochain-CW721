use cosmwasm_schema::cw_serde;
use cosmwasm_std::Uint128;
use cw_storage_plus::Map;

/// Informations supplémentaires pour chaque NFT.
#[cw_serde]
pub struct NftData {
    pub last_price: Uint128,
}

/// Prix enregistré par identifiant NFT.
pub const NFT_DATA: Map<&str, NftData> = Map::new("nft_data");
