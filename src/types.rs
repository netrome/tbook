use near_sdk::{near, AccountId};

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Default,
    derive_more::From,
    derive_more::AsRef,
    derive_more::Deref,
    derive_more::DerefMut,
)]
#[near(serializers=[json, borsh])]
pub struct OrderId(pub u32);

// Limitation: Orders are always 1:1.
// You can only exchange one gromit-coin for one wallace-coin
// and vice versa.
#[derive(Debug, Clone, PartialEq, Eq)]
#[near(serializers=[json, borsh])]
pub struct Order {
    pub owner: AccountId,
    pub type_: OrderType,
}

#[near(serializers=[json, borsh])]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderType {
    Buy,
    Sell,
}

impl OrderId {
    pub fn next(&self) -> OrderId {
        self.checked_add(1)
            .expect("order ID overflow - thank you for exhausting my contract :)")
            .into()
    }
}

impl Order {
    pub fn new(owner: AccountId, type_: OrderType) -> Self {
        Self { owner, type_ }
    }

    pub fn is_buy(&self) -> bool {
        matches!(self.type_, OrderType::Buy)
    }

    pub fn is_sell(&self) -> bool {
        matches!(self.type_, OrderType::Sell)
    }
}
