// Find all our documentation at https://docs.near.org
use near_sdk::{env, json_types::U128, log, near, store::IterableMap, AccountId, PromiseOrValue};

use crate::types;

// Define the contract structure
#[near(contract_state)]
pub struct Contract {
    orders: IterableMap<types::OrderId, types::Order>,
    source_token: AccountId,
    target_token: AccountId,
}

// Define the default, which automatically initializes the contract
impl Default for Contract {
    fn default() -> Self {
        let prefix: [u8; 1] = [0];
        let source_token = "wallace-coin.testnet".into();
        let target_token = "gromit-coin.testnet".into();

        Self {
            orders: IterableMap::new(&prefix),
            source_token,
            target_token,
        }
    }
}

// Implement the contract structure
#[near]
impl Contract {
    // Callback to receive tokens
    fn ft_on_transfer(
        &mut self,
        sender_id: AccountId,
        amount: U128,
        msg: String,
    ) -> PromiseOrValue<U128> {
        let token_id = env::predecessor_account_id();
        let sender_id = env::signer_account_id();

        todo!();
    }

    pub fn submit(&mut self, order: types::Order) -> types::OrderId {
        let next_id = self
            .orders
            .keys()
            .next_back()
            .copied()
            .unwrap_or_default()
            .next();

        self.orders.insert(next_id, order);

        next_id
    }

    pub fn cancel(&mut self, order_id: types::OrderId) -> bool {
        self.orders.remove(&order_id).is_some()
    }

    pub fn execute(&mut self, buy_id: types::OrderId, sell_id: types::OrderId) {
        let buy_order = self.orders.get(&buy_id).expect("order doesn't exist");
        assert!(buy_order.is_buy());

        let sell_order = self.orders.get(&sell_id).expect("order doesn't exist");
        assert!(sell_order.is_sell());
    }
}

/*
 * The rest of this file holds the inline tests for the code above
 * Learn more about Rust tests: https://doc.rust-lang.org/book/ch11-01-writing-tests.html
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_default_greeting() {
        let contract = Contract::default();
    }

    #[test]
    fn set_then_get_greeting() {
        let mut contract = Contract::default();
    }
}
