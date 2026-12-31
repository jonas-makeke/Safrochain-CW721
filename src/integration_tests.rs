#[cfg(test)]
mod tests {
    use crate::contract;
    use crate::helpers::CwTemplateContract;
    use crate::msg::{ExecuteMsg, InstantiateMsg, LastPriceResponse, QueryMsg};

    use cosmwasm_std::{coin, Addr, Empty, Uint128};
    use cw721::msg::{Cw721ExecuteMsg, OwnerOfResponse};
    use cw721::{DefaultOptionalCollectionExtensionMsg, EmptyOptionalNftExtensionMsg};
    use cw_multi_test::{App, Contract, ContractWrapper, Executor};

    pub fn contract_template() -> Box<dyn Contract<Empty>> {
        let contract =
            ContractWrapper::new(contract::execute, contract::instantiate, contract::query);

        Box::new(contract)
    }

    fn proper_instantiate() -> (App, CwTemplateContract, Addr, Addr, Addr) {
        let mut app = App::default();

        let minter = app.api().addr_make("MINTER");
        let user = app.api().addr_make("USER");
        let buyer = app.api().addr_make("BUYER");

        let code_id = app.store_code(contract_template());

        let msg = InstantiateMsg {
            name: "Safrochain NFT".to_string(),
            symbol: "SAFNFT".to_string(),
            minter: minter.to_string(),
        };

        let contract_addr = app
            .instantiate_contract(code_id, minter.clone(), &msg, &[], "Safrochain NFT", None)
            .unwrap();

        let nft_contract = CwTemplateContract(contract_addr);

        (app, nft_contract, minter, user, buyer)
    }

    fn mint_test_nft(app: &mut App, contract: &CwTemplateContract, minter: &Addr, owner: &Addr) {
        let msg = ExecuteMsg::Mint {
            token_id: "nft001".to_string(),
            owner: owner.to_string(),
            token_uri: Some("https://example.com/nft001".to_string()),
            initial_price: Uint128::new(100),
        };

        let cosmos_msg = contract.call(msg).unwrap();

        app.execute(minter.clone(), cosmos_msg).unwrap();
    }

    // TEST 1 : création d'un NFT avec son prix initial.
    #[test]
    fn mint_nft_with_initial_price() {
        let (mut app, contract, minter, user, _) = proper_instantiate();

        mint_test_nft(&mut app, &contract, &minter, &user);

        let price: LastPriceResponse = app
            .wrap()
            .query_wasm_smart(
                contract.addr(),
                &QueryMsg::LastPrice {
                    token_id: "nft001".to_string(),
                },
            )
            .unwrap();

        assert_eq!(price.last_price, Uint128::new(100));
    }

    // TEST 2 : consultation du propriétaire d'un NFT.
    #[test]
    fn query_nft_owner() {
        let (mut app, contract, minter, user, _) = proper_instantiate();

        mint_test_nft(&mut app, &contract, &minter, &user);

        let owner: OwnerOfResponse = app
            .wrap()
            .query_wasm_smart(
                contract.addr(),
                &QueryMsg::OwnerOf {
                    token_id: "nft001".to_string(),
                    include_expired: None,
                },
            )
            .unwrap();

        assert_eq!(owner.owner, user.to_string());
    }

    // TEST 3 : simulation d'achat et doublement du prix.
    #[test]
    fn simulate_buy_and_double_price() {
        let (mut app, contract, minter, user, buyer) = proper_instantiate();

        mint_test_nft(&mut app, &contract, &minter, &user);

        let msg = ExecuteMsg::Buy {
            token_id: "nft001".to_string(),
            new_owner: buyer.to_string(),
        };

        let cosmos_msg = contract.call(msg).unwrap();

        app.execute(user.clone(), cosmos_msg).unwrap();

        let owner: OwnerOfResponse = app
            .wrap()
            .query_wasm_smart(
                contract.addr(),
                &QueryMsg::OwnerOf {
                    token_id: "nft001".to_string(),
                    include_expired: None,
                },
            )
            .unwrap();

        let price: LastPriceResponse = app
            .wrap()
            .query_wasm_smart(
                contract.addr(),
                &QueryMsg::LastPrice {
                    token_id: "nft001".to_string(),
                },
            )
            .unwrap();

        assert_eq!(owner.owner, buyer.to_string());
        assert_eq!(price.last_price, Uint128::new(200));
    }

    // TEST 4 : un utilisateur non propriétaire ne peut pas acheter.
    #[test]
    fn unauthorized_user_cannot_buy() {
        let (mut app, contract, minter, user, buyer) = proper_instantiate();

        mint_test_nft(&mut app, &contract, &minter, &user);

        let msg = ExecuteMsg::Buy {
            token_id: "nft001".to_string(),
            new_owner: buyer.to_string(),
        };

        let cosmos_msg = contract.call(msg).unwrap();

        let result = app.execute(buyer, cosmos_msg);

        assert!(result.is_err());
    }

    // TEST 5 : le prix initial ne peut pas être égal à zéro.
    #[test]
    fn mint_rejects_zero_price() {
        let (mut app, contract, minter, user, _) = proper_instantiate();

        let msg = ExecuteMsg::Mint {
            token_id: "nft002".to_string(),
            owner: user.to_string(),
            token_uri: None,
            initial_price: Uint128::zero(),
        };

        let cosmos_msg = contract.call(msg).unwrap();

        let result = app.execute(minter, cosmos_msg);

        assert!(result.is_err());
    }

    // TEST 6 : un transfert CW721 direct est interdit.
    #[test]
    fn direct_cw721_transfer_is_disabled() {
        let (mut app, contract, minter, user, buyer) = proper_instantiate();

        mint_test_nft(&mut app, &contract, &minter, &user);

        let cw721_msg = Cw721ExecuteMsg::<
            EmptyOptionalNftExtensionMsg,
            DefaultOptionalCollectionExtensionMsg,
            Empty,
        >::TransferNft {
            token_id: "nft001".to_string(),
            recipient: buyer.to_string(),
        };

        let msg = ExecuteMsg::Cw721(cw721_msg);
        let cosmos_msg = contract.call(msg).unwrap();

        let result = app.execute(user, cosmos_msg);

        assert!(result.is_err());
    }

    // TEST 7 : les paiements sont refusés.
    #[test]
    fn payments_are_rejected() {
        let (mut app, contract, minter, user, _) = proper_instantiate();

        let result = app.execute(
            minter,
            cosmwasm_std::WasmMsg::Execute {
                contract_addr: contract.addr().to_string(),
                msg: cosmwasm_std::to_json_binary(&ExecuteMsg::Mint {
                    token_id: "nft003".to_string(),
                    owner: user.to_string(),
                    token_uri: None,
                    initial_price: Uint128::new(100),
                })
                .unwrap(),
                funds: vec![coin(10, "utest")],
            }
            .into(),
        );

        assert!(result.is_err());
    }

    // TEST 8 : un utilisateur non autorisé ne peut pas créer un NFT.
    #[test]
    fn unauthorized_user_cannot_mint() {
        let (mut app, contract, _minter, user, buyer) = proper_instantiate();

        let msg = ExecuteMsg::Mint {
            token_id: "nft004".to_string(),
            owner: buyer.to_string(),
            token_uri: None,
            initial_price: Uint128::new(100),
        };

        let cosmos_msg = contract.call(msg).unwrap();
        let result = app.execute(user, cosmos_msg);

        assert!(result.is_err());
    }

    // TEST 9 : le doublement du prix est refusé en cas de dépassement.
    #[test]
    fn buy_rejects_price_overflow() {
        let (mut app, contract, minter, user, buyer) = proper_instantiate();

        let msg = ExecuteMsg::Mint {
            token_id: "nft005".to_string(),
            owner: user.to_string(),
            token_uri: None,
            initial_price: Uint128::MAX,
        };

        let cosmos_msg = contract.call(msg).unwrap();
        app.execute(minter, cosmos_msg).unwrap();

        let msg = ExecuteMsg::Buy {
            token_id: "nft005".to_string(),
            new_owner: buyer.to_string(),
        };

        let cosmos_msg = contract.call(msg).unwrap();
        let result = app.execute(user.clone(), cosmos_msg);

        assert!(result.is_err());

        let owner: OwnerOfResponse = app
            .wrap()
            .query_wasm_smart(
                contract.addr(),
                &QueryMsg::OwnerOf {
                    token_id: "nft005".to_string(),
                    include_expired: None,
                },
            )
            .unwrap();

        assert_eq!(owner.owner, user.to_string());

        let price: LastPriceResponse = app
            .wrap()
            .query_wasm_smart(
                contract.addr(),
                &QueryMsg::LastPrice {
                    token_id: "nft005".to_string(),
                },
            )
            .unwrap();

        assert_eq!(price.last_price, Uint128::MAX);
    }

    // TEST 10 : un identifiant NFT ne peut pas être utilisé deux fois.
    #[test]
    fn mint_rejects_duplicate_token_id() {
        let (mut app, contract, minter, user, buyer) = proper_instantiate();

        // Première création : elle doit réussir.
        let first_msg = ExecuteMsg::Mint {
            token_id: "nft006".to_string(),
            owner: user.to_string(),
            token_uri: None,
            initial_price: Uint128::new(100),
        };

        let first_cosmos_msg = contract.call(first_msg).unwrap();

        app.execute(minter.clone(), first_cosmos_msg).unwrap();

        // Deuxième création avec le même identifiant : elle doit échouer.
        let second_msg = ExecuteMsg::Mint {
            token_id: "nft006".to_string(),
            owner: buyer.to_string(),
            token_uri: None,
            initial_price: Uint128::new(200),
        };

        let second_cosmos_msg = contract.call(second_msg).unwrap();

        let result = app.execute(minter, second_cosmos_msg);

        assert!(result.is_err());

        // Vérifier que le propriétaire initial n'a pas changé.
        let owner: OwnerOfResponse = app
            .wrap()
            .query_wasm_smart(
                contract.addr(),
                &QueryMsg::OwnerOf {
                    token_id: "nft006".to_string(),
                    include_expired: None,
                },
            )
            .unwrap();

        assert_eq!(owner.owner, user.to_string());

        // Vérifier que le prix initial est toujours conservé.
        let price: LastPriceResponse = app
            .wrap()
            .query_wasm_smart(
                contract.addr(),
                &QueryMsg::LastPrice {
                    token_id: "nft006".to_string(),
                },
            )
            .unwrap();

        assert_eq!(price.last_price, Uint128::new(100));
    }

    // TEST 11 : un propriétaire ne peut pas transférer le NFT à lui-même.
    #[test]
    fn buy_rejects_same_owner() {
        let (mut app, contract, minter, user, _) = proper_instantiate();

        mint_test_nft(&mut app, &contract, &minter, &user);

        let msg = ExecuteMsg::Buy {
            token_id: "nft001".to_string(),
            new_owner: user.to_string(),
        };

        let cosmos_msg = contract.call(msg).unwrap();
        let result = app.execute(user.clone(), cosmos_msg);

        assert!(result.is_err());

        let owner: OwnerOfResponse = app
            .wrap()
            .query_wasm_smart(
                contract.addr(),
                &QueryMsg::OwnerOf {
                    token_id: "nft001".to_string(),
                    include_expired: None,
                },
            )
            .unwrap();

        assert_eq!(owner.owner, user.to_string());
    }

    // TEST 12 : une adresse de destination invalide est rejetée.
    #[test]
    fn buy_rejects_invalid_new_owner_address() {
        let (mut app, contract, minter, user, _) = proper_instantiate();

        mint_test_nft(&mut app, &contract, &minter, &user);

        let msg = ExecuteMsg::Buy {
            token_id: "nft001".to_string(),
            new_owner: "x".to_string(),
        };

        let cosmos_msg = contract.call(msg).unwrap();
        let result = app.execute(user, cosmos_msg);

        assert!(result.is_err());
    }

    // TEST 13 : une requête LastPrice sur un NFT inexistant échoue.
    #[test]
    fn last_price_rejects_nonexistent_nft() {
        let (app, contract, _, _, _) = proper_instantiate();

        let result: Result<LastPriceResponse, _> = app.wrap().query_wasm_smart(
            contract.addr(),
            &QueryMsg::LastPrice {
                token_id: "unknown-nft".to_string(),
            },
        );

        assert!(result.is_err());
    }
}
