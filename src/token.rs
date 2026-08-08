//! Owned CEP-95 NFT contract (mint gated by Ownable).
use odra::casper_types::bytesrepr::Bytes;
use odra::casper_types::U256;
use odra::prelude::*;
use odra_modules::access::Ownable;
use odra_modules::cep95::{CEP95Interface, Cep95};

/// Owned CEP-95 token with mint/burn.
#[odra::module]
pub struct OwnedCep95 {
    ownable: SubModule<Ownable>,
    token: SubModule<Cep95>,
}

#[odra::module]
impl OwnedCep95 {
    /// Initializes the contract with the given parameters.
    pub fn init(&mut self, name: String, symbol: String) {
        let owner = self.env().caller();
        self.ownable.init(owner);
        self.token.init(name, symbol);
    }

    delegate! {
        to self.token {
            fn name(&self) -> String;
            fn symbol(&self) -> String;
            fn balance_of(&self, owner: Address) -> U256;
            fn owner_of(&self, token_id: U256) -> Option<Address>;
            fn safe_transfer_from(&mut self, from: Address, to: Address, token_id: U256, data: Option<Bytes>);
            fn transfer_from(&mut self, from: Address, to: Address, token_id: U256);
            fn approve(&mut self, spender: Address, token_id: U256);
            fn revoke_approval(&mut self, token_id: U256);
            fn approved_for(&self, token_id: U256) -> Option<Address>;
            fn approve_for_all(&mut self, operator: Address);
            fn revoke_approval_for_all(&mut self, operator: Address);
            fn is_approved_for_all(&self, owner: Address, operator: Address) -> bool;
            fn token_metadata(&self, token_id: U256) -> Vec<(String, String)>;
        }
    }

    delegate! {
        to self.ownable {
            fn get_owner(&self) -> Address;
            fn transfer_ownership(&mut self, new_owner: &Address);
        }
    }

    /// Mints a new token. Only the contract owner may call this.
    pub fn mint(&mut self, to: Address, token_id: U256, metadata: Vec<(String, String)>) {
        self.ownable.assert_owner(&self.env().caller());
        self.token.raw_mint(to, token_id, metadata);
    }

    /// Burns a token. Only the current token owner may call this.
    pub fn burn(&mut self, token_id: U256) {
        let owner = self.token.owner_of(token_id);
        let caller = self.env().caller();
        if Some(caller) == owner {
            self.token.raw_burn(token_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use odra::host::Deployer;

    #[test]
    fn init_and_mint() {
        let env = odra_test::env();
        let mut contract = OwnedCep95::deploy(
            &env,
            OwnedCep95InitArgs {
                name: "Test".to_string(),
                symbol: "TST".to_string(),
            },
        );
        assert_eq!(contract.name(), "Test");
        assert_eq!(contract.symbol(), "TST");

        let owner = env.caller();
        let token_id = 1.into();
        contract.mint(
            owner,
            token_id,
            vec![("key".to_string(), "value".to_string())],
        );
        assert_eq!(contract.owner_of(token_id), Some(owner));
    }
}
