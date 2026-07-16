#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, IntoVal, Symbol, Vec};

#[contracttype]
pub enum DataKey {
    Matrix,
    FeeTaker,
}

#[contract]
pub struct VaultconnectRouter;

#[contractimpl]
impl VaultconnectRouter {
    pub fn initialize(env: Env, matrix: Address, fee_taker: Address) {
        if env.storage().instance().has(&DataKey::Matrix) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Matrix, &matrix);
        env.storage().instance().set(&DataKey::FeeTaker, &fee_taker);
    }

    pub fn execute_trade_with_fee(
        env: Env,
        to: Address,
        amount_in: i128,
        min_amount_out: i128,
        token_in: Address,
    ) -> i128 {
        to.require_auth();
        let matrix: Address = env.storage().instance().get(&DataKey::Matrix).unwrap();
        let fee_taker: Address = env.storage().instance().get(&DataKey::FeeTaker).unwrap();

        let fee = amount_in / 100; // 1% fee
        let amount_after_fee = amount_in - fee;

        if fee > 0 {
            let transfer_fee_args: Vec<soroban_sdk::Val> = (&to, &fee_taker, fee).into_val(&env);
            env.invoke_contract::<()>(&token_in, &Symbol::new(&env, "transfer"), transfer_fee_args);
        }

        let swap_args: Vec<soroban_sdk::Val> =
            (&to, amount_after_fee, min_amount_out, &token_in).into_val(&env);
        let amount_out: i128 =
            env.invoke_contract(&matrix, &Symbol::new(&env, "execute_trade"), swap_args);

        env.events()
            .publish((Symbol::new(&env, "route_trade"), to.clone()), amount_out);
        amount_out
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::{Address, Env, String};
    use vaultconnect_matrix::{VaultconnectMatrix, VaultconnectMatrixClient};
    use vaultconnect_token::{VaultconnectToken, VaultconnectTokenClient};

    #[test]
    fn test_router_flow() {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        let fee_taker = Address::generate(&env);

        // Register and initialize Token A
        let token_a_id = env.register_contract(None, VaultconnectToken);
        let token_a = VaultconnectTokenClient::new(&env, &token_a_id);
        token_a.initialize(
            &admin,
            &7,
            &String::from_str(&env, "Token A"),
            &String::from_str(&env, "TKNA"),
        );

        // Register and initialize Token B
        let token_b_id = env.register_contract(None, VaultconnectToken);
        let token_b = VaultconnectTokenClient::new(&env, &token_b_id);
        token_b.initialize(
            &admin,
            &7,
            &String::from_str(&env, "Token B"),
            &String::from_str(&env, "TKNB"),
        );

        // Register and initialize Matrix pool
        let pool_id = env.register_contract(None, VaultconnectMatrix);
        let pool = VaultconnectMatrixClient::new(&env, &pool_id);
        pool.initialize(&token_a_id, &token_b_id);

        // Register and initialize Router
        let router_id = env.register_contract(None, VaultconnectRouter);
        let router = VaultconnectRouterClient::new(&env, &router_id);
        router.initialize(&pool_id, &fee_taker);

        // Mint initial tokens to user
        token_a.mint(&user, &100000i128);
        token_b.mint(&user, &200000i128);

        // Provision capital (Add liquidity)
        pool.provision_capital(&user, &10000i128, &20000i128);

        // Execute trade with fee through the Router (A -> B)
        // amount_in = 10000
        // fee = 100 (1%) -> transferred to fee_taker
        // amount_after_fee = 9900
        // expected out = (9900 * 997 * 20000) / (10000 * 1000 + 9900 * 997)
        //              = 197406000 / 19870.3 => 9934
        let amount_out = router.execute_trade_with_fee(&user, &10000i128, &100i128, &token_a_id);
        assert_eq!(amount_out, 9934);

        // Check fee balance
        assert_eq!(token_a.balance(&fee_taker), 100);
        // Check pool balance
        assert_eq!(token_a.balance(&pool_id), 19900); // 10000 (init) + 9900 (swap input)
                                                      // Check user balance
        assert_eq!(token_a.balance(&user), 80000); // 100000 - 10000 - 10000 = 80000
    }
}
