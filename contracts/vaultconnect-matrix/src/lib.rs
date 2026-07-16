#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, IntoVal, Symbol, Vec};

#[contracttype]
pub enum DataKey {
    TokenA,
    TokenB,
    ReserveA,
    ReserveB,
    TotalShares,
    ShareBalance(Address),
}

#[contract]
pub struct VaultconnectMatrix;

#[contractimpl]
impl VaultconnectMatrix {
    pub fn initialize(env: Env, token_a: Address, token_b: Address) {
        if env.storage().instance().has(&DataKey::TokenA) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::TokenA, &token_a);
        env.storage().instance().set(&DataKey::TokenB, &token_b);
        env.storage().instance().set(&DataKey::ReserveA, &0i128);
        env.storage().instance().set(&DataKey::ReserveB, &0i128);
        env.storage().instance().set(&DataKey::TotalShares, &0i128);
    }

    pub fn provision_capital(env: Env, to: Address, amount_a: i128, amount_b: i128) -> i128 {
        to.require_auth();
        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let token_b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();

        let reserve_a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap();
        let reserve_b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap();
        let total_shares: i128 = env.storage().instance().get(&DataKey::TotalShares).unwrap();

        let shares = if total_shares == 0 {
            amount_a
        } else {
            let share_a = (amount_a * total_shares) / reserve_a;
            let share_b = (amount_b * total_shares) / reserve_b;
            if share_a < share_b {
                share_a
            } else {
                share_b
            }
        };

        if shares <= 0 {
            panic!("insufficient liquidity minted");
        }

        let transfer_args_a: Vec<soroban_sdk::Val> =
            (&to, &env.current_contract_address(), amount_a).into_val(&env);
        env.invoke_contract::<()>(&token_a, &Symbol::new(&env, "transfer"), transfer_args_a);

        let transfer_args_b: Vec<soroban_sdk::Val> =
            (&to, &env.current_contract_address(), amount_b).into_val(&env);
        env.invoke_contract::<()>(&token_b, &Symbol::new(&env, "transfer"), transfer_args_b);

        let mut user_shares: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::ShareBalance(to.clone()))
            .unwrap_or(0);
        user_shares += shares;
        env.storage()
            .persistent()
            .set(&DataKey::ShareBalance(to.clone()), &user_shares);

        env.storage()
            .instance()
            .set(&DataKey::TotalShares, &(total_shares + shares));
        env.storage()
            .instance()
            .set(&DataKey::ReserveA, &(reserve_a + amount_a));
        env.storage()
            .instance()
            .set(&DataKey::ReserveB, &(reserve_b + amount_b));

        env.events()
            .publish((Symbol::new(&env, "prov_cap"), to), shares);
        shares
    }

    pub fn execute_trade(
        env: Env,
        to: Address,
        amount_in: i128,
        min_amount_out: i128,
        token_in: Address,
    ) -> i128 {
        to.require_auth();
        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let token_b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();

        let is_a_in = token_in == token_a;
        if !is_a_in && token_in != token_b {
            panic!("invalid token");
        }

        let reserve_in: i128 = env
            .storage()
            .instance()
            .get(if is_a_in {
                &DataKey::ReserveA
            } else {
                &DataKey::ReserveB
            })
            .unwrap();
        let reserve_out: i128 = env
            .storage()
            .instance()
            .get(if is_a_in {
                &DataKey::ReserveB
            } else {
                &DataKey::ReserveA
            })
            .unwrap();

        let amount_in_with_fee = amount_in * 997;
        let numerator = amount_in_with_fee * reserve_out;
        let denominator = (reserve_in * 1000) + amount_in_with_fee;
        let amount_out = numerator / denominator;

        if amount_out < min_amount_out {
            panic!("slippage exceeded");
        }

        let token_out = if is_a_in {
            token_b.clone()
        } else {
            token_a.clone()
        };

        let transfer_in_args: Vec<soroban_sdk::Val> =
            (&to, &env.current_contract_address(), amount_in).into_val(&env);
        env.invoke_contract::<()>(&token_in, &Symbol::new(&env, "transfer"), transfer_in_args);

        let transfer_out_args: Vec<soroban_sdk::Val> =
            (&env.current_contract_address(), &to, amount_out).into_val(&env);
        env.invoke_contract::<()>(
            &token_out,
            &Symbol::new(&env, "transfer"),
            transfer_out_args,
        );

        env.storage().instance().set(
            if is_a_in {
                &DataKey::ReserveA
            } else {
                &DataKey::ReserveB
            },
            &(reserve_in + amount_in),
        );
        env.storage().instance().set(
            if is_a_in {
                &DataKey::ReserveB
            } else {
                &DataKey::ReserveA
            },
            &(reserve_out - amount_out),
        );

        env.events()
            .publish((Symbol::new(&env, "swap"), to), amount_out);
        amount_out
    }

    pub fn reclaim_capital(env: Env, to: Address, shares: i128) -> (i128, i128) {
        to.require_auth();
        let mut user_shares: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::ShareBalance(to.clone()))
            .unwrap_or(0);
        if user_shares < shares {
            panic!("insufficient shares");
        }

        let total_shares: i128 = env.storage().instance().get(&DataKey::TotalShares).unwrap();
        let reserve_a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap();
        let reserve_b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap();

        let amount_a = (shares * reserve_a) / total_shares;
        let amount_b = (shares * reserve_b) / total_shares;

        if amount_a <= 0 || amount_b <= 0 {
            panic!("insufficient liquidity burned");
        }

        user_shares -= shares;
        env.storage()
            .persistent()
            .set(&DataKey::ShareBalance(to.clone()), &user_shares);
        env.storage()
            .instance()
            .set(&DataKey::TotalShares, &(total_shares - shares));
        env.storage()
            .instance()
            .set(&DataKey::ReserveA, &(reserve_a - amount_a));
        env.storage()
            .instance()
            .set(&DataKey::ReserveB, &(reserve_b - amount_b));

        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let token_b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();

        let transfer_a_args: Vec<soroban_sdk::Val> =
            (&env.current_contract_address(), &to, amount_a).into_val(&env);
        env.invoke_contract::<()>(&token_a, &Symbol::new(&env, "transfer"), transfer_a_args);

        let transfer_b_args: Vec<soroban_sdk::Val> =
            (&env.current_contract_address(), &to, amount_b).into_val(&env);
        env.invoke_contract::<()>(&token_b, &Symbol::new(&env, "transfer"), transfer_b_args);

        env.events()
            .publish((Symbol::new(&env, "reclaim"), to), shares);
        (amount_a, amount_b)
    }

    pub fn get_reserves(env: Env) -> (i128, i128) {
        let reserve_a: i128 = env
            .storage()
            .instance()
            .get(&DataKey::ReserveA)
            .unwrap_or(0);
        let reserve_b: i128 = env
            .storage()
            .instance()
            .get(&DataKey::ReserveB)
            .unwrap_or(0);
        (reserve_a, reserve_b)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::{Address, Env, String};
    use vaultconnect_token::{VaultconnectToken, VaultconnectTokenClient};

    #[test]
    fn test_amm_flow() {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let user = Address::generate(&env);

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

        // Register and initialize Matrix AMM pool
        let pool_id = env.register_contract(None, VaultconnectMatrix);
        let pool = VaultconnectMatrixClient::new(&env, &pool_id);
        pool.initialize(&token_a_id, &token_b_id);

        // Mint initial tokens to user
        token_a.mint(&user, &100000i128);
        token_b.mint(&user, &200000i128);

        // Provision capital (Add liquidity)
        let shares = pool.provision_capital(&user, &10000i128, &20000i128);
        assert_eq!(shares, 10000); // Constant-product matrix first share is amount_a
        assert_eq!(token_a.balance(&pool_id), 10000);
        assert_eq!(token_b.balance(&pool_id), 20000);

        // Execute trade (Swap A for B)
        // amount_in = 1000
        // expected out = (1000 * 997 * 20000) / (10000 * 1000 + 1000 * 997)
        //              = 19940000 / 10997 = 1813.2 => 1813
        let amount_out = pool.execute_trade(&user, &1000i128, &100i128, &token_a_id);
        assert_eq!(amount_out, 1813);
        assert_eq!(token_a.balance(&pool_id), 11000);
        assert_eq!(token_b.balance(&pool_id), 18187); // 20000 - 1813

        // Reclaim capital (Remove liquidity)
        let (reclaimed_a, reclaimed_b) = pool.reclaim_capital(&user, &10000i128);
        assert_eq!(reclaimed_a, 11000);
        assert_eq!(reclaimed_b, 18187);
        assert_eq!(token_a.balance(&pool_id), 0);
        assert_eq!(token_b.balance(&pool_id), 0);
    }
}
