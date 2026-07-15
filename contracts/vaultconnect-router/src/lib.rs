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
