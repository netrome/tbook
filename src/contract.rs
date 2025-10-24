use std::{collections::BTreeMap, sync::LazyLock};

use near_contract_standards::fungible_token::{core::ext_ft_core, receiver::FungibleTokenReceiver};
// Find all our documentation at https://docs.near.org
use near_sdk::{
    env, json_types::U128, near, store::IterableMap, AccountId, NearToken, PromiseOrValue,
};

use crate::types;

// Define the contract structure
#[near(contract_state)]
pub struct Contract {
    orders: IterableMap<types::OrderId, types::Order>,
    source_token: AccountId,
    target_token: AccountId,
}

static DEFAULT_SOURCE_TOKEN: LazyLock<AccountId> =
    LazyLock::new(|| "wallace-coin.testnet".to_string().try_into().unwrap());
static DEFAULT_TARGET_TOKEN: LazyLock<AccountId> =
    LazyLock::new(|| "gromit-coin.testnet".to_string().try_into().unwrap());

// Define the default, which automatically initializes the contract
impl Default for Contract {
    fn default() -> Self {
        let prefix: [u8; 1] = [0];
        Self {
            orders: IterableMap::new(&prefix),
            source_token: DEFAULT_SOURCE_TOKEN.clone(),
            target_token: DEFAULT_TARGET_TOKEN.clone(),
        }
    }
}

#[near]
impl FungibleTokenReceiver for Contract {
    fn ft_on_transfer(
        &mut self,
        sender_id: AccountId,
        amount: U128,
        msg: String,
    ) -> PromiseOrValue<U128> {
        drop(msg);

        let refund_amount = U128(amount.0.checked_sub(1).expect("amount too low"));

        let deposit_token_id = env::predecessor_account_id();
        let order_type = self.order_type(deposit_token_id);

        let order = types::Order::new(sender_id, order_type);

        self.submit(order);

        PromiseOrValue::Value(refund_amount)
    }
}

// Implement the contract structure
#[near]
impl Contract {
    #[init]
    pub fn init(source_token: AccountId, target_token: AccountId) -> Self {
        let prefix: [u8; 1] = [0];
        Self {
            orders: IterableMap::new(&prefix),
            source_token,
            target_token,
        }
    }

    pub fn orders(&self) -> BTreeMap<types::OrderId, types::Order> {
        self.orders
            .iter()
            .map(|(id, order)| (id.clone(), order.clone()))
            .collect()
    }

    pub fn cancel(&mut self, order_id: types::OrderId) {
        let recipient = env::predecessor_account_id();

        let Some(order) = self.orders.remove(&order_id) else {
            panic!("order doesn't exist");
        };

        let recipient_token = self.cancel_recipient_token(order.type_);

        ext_ft_core::ext(recipient_token)
            .with_attached_deposit(NearToken::from_yoctonear(1))
            .ft_transfer(recipient, U128(1), None);
    }

    pub fn execute(&mut self, buy_id: types::OrderId, sell_id: types::OrderId) {
        let buy_order = self.orders.get(&buy_id).expect("order doesn't exist");
        assert!(buy_order.is_buy());

        let sell_order = self.orders.get(&sell_id).expect("order doesn't exist");
        assert!(sell_order.is_sell());

        ext_ft_core::ext(self.target_token.clone())
            .with_attached_deposit(NearToken::from_yoctonear(1))
            .ft_transfer(buy_order.owner.clone(), U128(1), None);

        ext_ft_core::ext(self.source_token.clone())
            .with_attached_deposit(NearToken::from_yoctonear(1))
            .ft_transfer(sell_order.owner.clone(), U128(1), None);
    }
}

impl Contract {
    fn order_type(&self, deposit_token_id: AccountId) -> types::OrderType {
        if deposit_token_id == self.source_token {
            types::OrderType::Buy
        } else if deposit_token_id == self.target_token {
            types::OrderType::Sell
        } else {
            panic!("invalid deposit token")
        }
    }

    fn cancel_recipient_token(&self, order_type: types::OrderType) -> AccountId {
        match order_type {
            types::OrderType::Buy => self.source_token.clone(),
            types::OrderType::Sell => self.target_token.clone(),
        }
    }

    fn submit(&mut self, order: types::Order) -> types::OrderId {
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
}

/*AccountId::try_from("gromit-coin.testnet".to_string()).unwrap()
 * The rest of this file holds the inline tests for the code above
 * Learn more about Rust tests: https://doc.rust-lang.org/book/ch11-01-writing-tests.html
 */
#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use near_sdk::{test_utils::VMContextBuilder, testing_env};

    use crate::types::OrderId;

    use super::*;

    #[test]
    fn ft_on_transfer__should_create_order() {
        // Given
        let sender_id = alice();
        let mut contract = Contract::default();

        let context = VMContextBuilder::new()
            .predecessor_account_id(DEFAULT_SOURCE_TOKEN.clone())
            .build();
        testing_env!(context);

        let msg = String::new();
        let amount = U128(10);

        // When
        let refund_amount = contract.ft_on_transfer(sender_id.clone(), amount, msg);

        // Then
        let expected_order = types::Order {
            owner: sender_id,
            type_: types::OrderType::Buy,
        };
        let PromiseOrValue::Value(refund_amount) = refund_amount else {
            panic!("refund_amount should be value");
        };

        assert_eq!(contract.orders.len(), 1);
        assert_eq!(contract.orders.values().next().unwrap(), &expected_order);
        assert_eq!(refund_amount.0, 9);
    }

    #[test]
    fn cancel__should_remove_order() {
        // Given
        let sender_id = alice();
        let mut contract = Contract::default();

        let order_id = types::OrderId(1337);
        let order = types::Order::new(sender_id.clone(), types::OrderType::Buy);
        contract.orders.insert(order_id, order);

        let context = VMContextBuilder::new()
            .predecessor_account_id(sender_id.clone())
            .build();
        testing_env!(context);

        // When
        contract.cancel(order_id);

        // Then
        contract.orders.is_empty();
    }

    #[test]
    fn set_then_get_greeting() {
        let mut contract = Contract::default();
    }

    fn alice() -> AccountId {
        AccountId::try_from("alice".to_string()).unwrap()
    }

    fn bob() -> AccountId {
        AccountId::try_from("bob".to_string()).unwrap()
    }
}
