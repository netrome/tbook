use near_sdk::{near, AccountId};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[near(serializers=[json, borsh])]
pub struct OrderId(u32);

// Limitation: Orders are always 1:1.
// You can only exchange one gromit-coin for one wallace-coin
// and vice versa.
#[near(serializers=[json, borsh])]
pub struct Order {
    owner: AccountId,
    type_: OrderType,
}

#[near(serializers=[json, borsh])]
pub enum OrderType {
    Buy,
    Sell,
}
