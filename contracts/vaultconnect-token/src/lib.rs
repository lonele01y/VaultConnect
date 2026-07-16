#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, String};

#[contracttype]
pub enum DataKey {
    Admin,
    Decimals,
    Name,
    Symbol,
    Balance(Address),
}

#[contract]
pub struct VaultconnectToken;

#[contractimpl]
impl VaultconnectToken {
    pub fn initialize(env: Env, admin: Address, decimals: u32, name: String, symbol: String) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Decimals, &decimals);
        env.storage().instance().set(&DataKey::Name, &name);
        env.storage().instance().set(&DataKey::Symbol, &symbol);
    }

    pub fn mint(env: Env, to: Address, amount: i128) {
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let mut balance = Self::balance(env.clone(), to.clone());
        balance += amount;
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &balance);

        env.events().publish((symbol_short!("mint"), to), amount);
    }

    pub fn burn(env: Env, from: Address, amount: i128) {
        if amount <= 0 {
            panic!("amount must be positive");
        }
        from.require_auth();

        let mut balance = Self::balance(env.clone(), from.clone());
        if balance < amount {
            panic!("insufficient balance");
        }
        balance -= amount;
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &balance);

        env.events().publish((symbol_short!("burn"), from), amount);
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        if amount <= 0 {
            panic!("amount must be positive");
        }
        from.require_auth();

        let mut from_balance = Self::balance(env.clone(), from.clone());
        if from_balance < amount {
            panic!("insufficient balance");
        }
        from_balance -= amount;
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &from_balance);

        let mut to_balance = Self::balance(env.clone(), to.clone());
        to_balance += amount;
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &to_balance);

        env.events()
            .publish((symbol_short!("transfer"), from, to), amount);
    }

    pub fn balance(env: Env, id: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(id))
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::{Address, Env, String};

    #[test]
    fn test_initialize_and_mint() {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let user = Address::generate(&env);

        let token_client =
            VaultconnectTokenClient::new(&env, &env.register_contract(None, VaultconnectToken));

        token_client.initialize(
            &admin,
            &7u32,
            &String::from_str(&env, "VCT Token"),
            &String::from_str(&env, "VCT"),
        );

        assert_eq!(token_client.balance(&user), 0);

        token_client.mint(&user, &1000i128);
        assert_eq!(token_client.balance(&user), 1000);
    }

    #[test]
    fn test_transfer() {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let user_a = Address::generate(&env);
        let user_b = Address::generate(&env);

        let token_client =
            VaultconnectTokenClient::new(&env, &env.register_contract(None, VaultconnectToken));
        token_client.initialize(
            &admin,
            &7u32,
            &String::from_str(&env, "VCT Token"),
            &String::from_str(&env, "VCT"),
        );

        token_client.mint(&user_a, &1000i128);
        token_client.transfer(&user_a, &user_b, &400i128);

        assert_eq!(token_client.balance(&user_a), 600);
        assert_eq!(token_client.balance(&user_b), 400);
    }

    #[test]
    fn test_burn() {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let user = Address::generate(&env);

        let token_client =
            VaultconnectTokenClient::new(&env, &env.register_contract(None, VaultconnectToken));
        token_client.initialize(
            &admin,
            &7u32,
            &String::from_str(&env, "VCT Token"),
            &String::from_str(&env, "VCT"),
        );

        token_client.mint(&user, &1000i128);
        token_client.burn(&user, &300i128);
        assert_eq!(token_client.balance(&user), 700);
    }
}
