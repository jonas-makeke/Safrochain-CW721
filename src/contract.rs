#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;

use cosmwasm_std::{
    from_json, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdError,
    StdResult, Uint128,
};

use cw2::set_contract_version;
use cw721::msg::{Cw721ExecuteMsg, Cw721InstantiateMsg, Cw721QueryMsg, OwnerOfResponse};
use cw721::traits::{Cw721Execute, Cw721Query};
use cw721::{DefaultOptionalCollectionExtensionMsg, EmptyOptionalNftExtensionMsg};
use cw721_base::Cw721BaseContract;

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg, LastPriceResponse, QueryMsg};
use crate::state::{NftData, NFT_DATA};

const CONTRACT_NAME: &str = "crates.io:safrochain-nft";
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    mut deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    let base = Cw721BaseContract::default();

    let base_msg = Cw721InstantiateMsg {
        name: msg.name,
        symbol: msg.symbol,
        collection_info_extension: None,
        minter: Some(msg.minter),
        creator: Some(info.sender.to_string()),
        withdraw_address: None,
    };

    let response = base.instantiate(deps.branch(), &env, &info, base_msg)?;

    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    Ok(response
        .add_attribute("contract", CONTRACT_NAME)
        .add_attribute("action", "instantiate"))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    if !info.funds.is_empty() {
        return Err(ContractError::Std(StdError::generic_err(
            "Payments are not accepted",
        )));
    }

    match msg {
        ExecuteMsg::Mint {
            token_id,
            owner,
            token_uri,
            initial_price,
        } => execute_mint(deps, env, info, token_id, owner, token_uri, initial_price),

        ExecuteMsg::Buy {
            token_id,
            new_owner,
        } => execute_buy(deps, env, info, token_id, new_owner),

        ExecuteMsg::Cw721(_) => Err(ContractError::Std(StdError::generic_err(
            "Standard CW721 execution is disabled",
        ))),
    }
}

fn execute_mint(
    mut deps: DepsMut,
    env: Env,
    info: MessageInfo,
    token_id: String,
    owner: String,
    token_uri: Option<String>,
    initial_price: Uint128,
) -> Result<Response, ContractError> {
    if initial_price.is_zero() {
        return Err(ContractError::InvalidPrice {});
    }

    let base = Cw721BaseContract::default();

    let msg = Cw721ExecuteMsg::<
        EmptyOptionalNftExtensionMsg,
        DefaultOptionalCollectionExtensionMsg,
        cosmwasm_std::Empty,
    >::Mint {
        token_id: token_id.clone(),
        owner,
        token_uri,
        extension: None,
    };

    let response = base.execute(deps.branch(), &env, &info, msg)?;

    NFT_DATA.save(
        deps.storage,
        &token_id,
        &NftData {
            last_price: initial_price,
        },
    )?;

    Ok(response
        .add_attribute("action", "mint_with_price")
        .add_attribute("token_id", token_id)
        .add_attribute("initial_price", initial_price))
}

fn execute_buy(
    mut deps: DepsMut,
    env: Env,
    info: MessageInfo,
    token_id: String,
    new_owner: String,
) -> Result<Response, ContractError> {
    let base = Cw721BaseContract::default();

    let owner_query = Cw721QueryMsg::<
        cw721::EmptyOptionalNftExtension,
        cw721::DefaultOptionalCollectionExtension,
        cosmwasm_std::Empty,
    >::OwnerOf {
        token_id: token_id.clone(),
        include_expired: None,
    };

    let owner_binary = base
        .query(deps.as_ref(), &env, owner_query)
        .map_err(|err| StdError::generic_err(err.to_string()))?;

    let owner_response: OwnerOfResponse = from_json(&owner_binary)?;

    if owner_response.owner != info.sender.as_str() {
        return Err(ContractError::Unauthorized {});
    }

    let current_owner_addr = deps.api.addr_validate(&owner_response.owner)?;
    let new_owner_addr = deps.api.addr_validate(&new_owner)?;

    if new_owner_addr == current_owner_addr {
        return Err(ContractError::Std(StdError::generic_err(
            "New owner must be different from current owner",
        )));
    }

    let nft_data = NFT_DATA
        .load(deps.storage, &token_id)
        .map_err(|_| ContractError::NftNotFound {})?;

    let new_price = nft_data
        .last_price
        .checked_mul(Uint128::new(2))
        .map_err(|_| ContractError::PriceOverflow {})?;

    let transfer_msg = Cw721ExecuteMsg::<
        EmptyOptionalNftExtensionMsg,
        DefaultOptionalCollectionExtensionMsg,
        cosmwasm_std::Empty,
    >::TransferNft {
        recipient: new_owner_addr.to_string(),
        token_id: token_id.clone(),
    };

    let response = base.execute(deps.branch(), &env, &info, transfer_msg)?;

    NFT_DATA.save(
        deps.storage,
        &token_id,
        &NftData {
            last_price: new_price,
        },
    )?;

    Ok(response
        .add_attribute("action", "local_buy_simulation")
        .add_attribute("token_id", token_id)
        .add_attribute("new_owner", new_owner_addr)
        .add_attribute("new_price", new_price))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::OwnerOf {
            token_id,
            include_expired,
        } => {
            let base = Cw721BaseContract::default();

            let query_msg = Cw721QueryMsg::<
                cw721::EmptyOptionalNftExtension,
                cw721::DefaultOptionalCollectionExtension,
                cosmwasm_std::Empty,
            >::OwnerOf {
                token_id,
                include_expired,
            };

            base.query(deps, &env, query_msg)
                .map_err(|err| StdError::generic_err(err.to_string()))
        }

        QueryMsg::LastPrice { token_id } => {
            let data = NFT_DATA.load(deps.storage, &token_id)?;

            to_json_binary(&LastPriceResponse {
                last_price: data.last_price,
            })
        }

        QueryMsg::Cw721(query_msg) => {
            let base = Cw721BaseContract::default();

            base.query(deps, &env, query_msg)
                .map_err(|err| StdError::generic_err(err.to_string()))
        }
    }
}
