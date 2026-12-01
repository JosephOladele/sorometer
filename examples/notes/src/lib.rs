#![no_std]
//! Per-owner notes in persistent storage. Write cost grows with the note's
//! size, which makes it a good subject for a profiler.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, Address, Bytes, Env, Symbol,
};

/// Notes larger than this are refused, well under the network's entry size limit.
pub const MAX_NOTE_BYTES: u32 = 8_192;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    TooLarge = 1,
    NotFound = 2,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NoteSaved {
    #[topic]
    pub owner: Address,
    pub key: Symbol,
    pub size: u32,
}

#[contract]
pub struct Notes;

#[contractimpl]
impl Notes {
    pub fn put(env: Env, owner: Address, key: Symbol, value: Bytes) -> Result<(), Error> {
        owner.require_auth();
        if value.len() > MAX_NOTE_BYTES {
            return Err(Error::TooLarge);
        }
        let size = value.len();
        env.storage()
            .persistent()
            .set(&(owner.clone(), key.clone()), &value);
        NoteSaved { owner, key, size }.publish(&env);
        Ok(())
    }

    pub fn get(env: Env, owner: Address, key: Symbol) -> Result<Bytes, Error> {
        env.storage()
            .persistent()
            .get(&(owner, key))
            .ok_or(Error::NotFound)
    }

    pub fn remove(env: Env, owner: Address, key: Symbol) -> Result<(), Error> {
        owner.require_auth();
        let entry = (owner, key);
        if !env.storage().persistent().has(&entry) {
            return Err(Error::NotFound);
        }
        env.storage().persistent().remove(&entry);
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{symbol_short, testutils::Address as _};

    #[test]
    fn stores_reads_and_removes() {
        let env = Env::default();
        env.mock_all_auths();
        let client = NotesClient::new(&env, &env.register(Notes, ()));
        let owner = Address::generate(&env);
        let note = Bytes::from_slice(&env, b"hello");

        client.put(&owner, &symbol_short!("a"), &note);
        assert_eq!(client.get(&owner, &symbol_short!("a")), note);
        client.remove(&owner, &symbol_short!("a"));
        assert_eq!(
            client.try_get(&owner, &symbol_short!("a")),
            Err(Ok(Error::NotFound))
        );
    }

    #[test]
    fn refuses_large_notes() {
        let env = Env::default();
        env.mock_all_auths();
        let client = NotesClient::new(&env, &env.register(Notes, ()));
        let owner = Address::generate(&env);
        let big = Bytes::from_array(&env, &[0u8; 8_193]);
        assert_eq!(
            client.try_put(&owner, &symbol_short!("big"), &big),
            Err(Ok(Error::TooLarge))
        );
    }
}
