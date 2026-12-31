use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::{Empty, Uint128};

use cw721::msg::{Cw721ExecuteMsg, Cw721QueryMsg};

use cw721::{
    DefaultOptionalCollectionExtension, DefaultOptionalCollectionExtensionMsg,
    EmptyOptionalNftExtension, EmptyOptionalNftExtensionMsg,
};

/// Message d'initialisation du contrat.
#[cw_serde]
pub struct InstantiateMsg {
    pub name: String,
    pub symbol: String,
    pub minter: String,
}

/// Messages d'exécution personnalisés.
#[cw_serde]
pub enum ExecuteMsg {
    /// Création d'un NFT avec son prix initial.
    Mint {
        token_id: String,
        owner: String,
        token_uri: Option<String>,
        initial_price: Uint128,
    },

    /// Simulation locale d'un achat.
    Buy { token_id: String, new_owner: String },

    /// Opérations standards CW721.
    Cw721(
        Cw721ExecuteMsg<EmptyOptionalNftExtensionMsg, DefaultOptionalCollectionExtensionMsg, Empty>,
    ),
}

/// Requêtes personnalisées.
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Consulter le propriétaire d'un NFT.
    #[returns(cw721::msg::OwnerOfResponse)]
    OwnerOf {
        token_id: String,
        include_expired: Option<bool>,
    },

    /// Consulter le dernier prix enregistré.
    #[returns(LastPriceResponse)]
    LastPrice { token_id: String },

    /// Requêtes standards CW721.
    #[returns(cosmwasm_std::Binary)]
    Cw721(Cw721QueryMsg<EmptyOptionalNftExtension, DefaultOptionalCollectionExtension, Empty>),
}

/// Réponse contenant le dernier prix.
#[cw_serde]
pub struct LastPriceResponse {
    pub last_price: Uint128,
}
