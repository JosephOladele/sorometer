#![no_std]
//! The smallest useful target: one number in instance storage.

use soroban_sdk::{contract, contractimpl, symbol_short, Env, Symbol};

const COUNT: Symbol = symbol_short!("COUNT");

#[contract]
pub struct Counter;

#[contractimpl]
impl Counter {
    /// Adds `by` to the count and returns the new count.
    pub fn increment(env: Env, by: u32) -> u32 {
        let count: u32 = env.storage().instance().get(&COUNT).unwrap_or(0) + by;
        env.storage().instance().set(&COUNT, &count);
        count
    }

    pub fn get(env: Env) -> u32 {
        env.storage().instance().get(&COUNT).unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn counts() {
        let env = Env::default();
        let client = CounterClient::new(&env, &env.register(Counter, ()));
        assert_eq!(client.increment(&2), 2);
        assert_eq!(client.increment(&3), 5);
        assert_eq!(client.get(), 5);
    }
}
