// Find all our documentation at https://docs.near.org
use near_sdk::{log, near, store::IterableMap};

use crate::types;

// Define the contract structure
#[near(contract_state)]
pub struct Contract {
    orders: IterableMap<types::OrderId, types::Order>,
}

// Define the default, which automatically initializes the contract
impl Default for Contract {
    fn default() -> Self {
        let prefix: [u8; 1] = [0];

        Self {
            orders: IterableMap::new(&prefix),
        }
    }
}

// Implement the contract structure
#[near]
impl Contract {
    pub fn submit_order(&self) -> types::OrderId {
        todo!();
    }

    pub fn cancel_order(&mut self, order_id: types::OrderId) {
        todo!();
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
