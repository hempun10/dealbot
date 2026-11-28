/// Where an item is in its life. Stored as text in `items.status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemStatus {
    Draft,
    Available,
    Reserved,
    Sold,
}

/// Who asks for a status change. Only the seller can publish, release or sell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    Seller,
    Agent,
}

impl ItemStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Available => "available",
            Self::Reserved => "reserved",
            Self::Sold => "sold",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(Self::Draft),
            "available" => Some(Self::Available),
            "reserved" => Some(Self::Reserved),
            "sold" => Some(Self::Sold),
            _ => None,
        }
    }

    /// The item state machine (docs/specs/2026-11-28-technical-design.md §8).
    pub fn can_move_to(self, to: Self, actor: Actor) -> bool {
        use ItemStatus::*;
        matches!(
            (self, to, actor),
            (Draft, Available, Actor::Seller)
                | (Available, Reserved, _)
                | (Reserved, Available, Actor::Seller)
                | (Available | Reserved, Sold, Actor::Seller)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Actor::*, ItemStatus::*, *};

    #[test]
    fn agent_can_reserve_but_never_sell_or_release() {
        assert!(Available.can_move_to(Reserved, Agent));
        assert!(!Available.can_move_to(Sold, Agent));
        assert!(!Reserved.can_move_to(Available, Agent));
        assert!(!Draft.can_move_to(Available, Agent));
    }

    #[test]
    fn seller_moves() {
        assert!(Draft.can_move_to(Available, Seller));
        assert!(Reserved.can_move_to(Sold, Seller));
        assert!(Reserved.can_move_to(Available, Seller));
        assert!(!Sold.can_move_to(Available, Seller));
        assert!(!Reserved.can_move_to(Reserved, Seller));
    }

    #[test]
    fn text_round_trip() {
        for status in [Draft, Available, Reserved, Sold] {
            assert_eq!(ItemStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(ItemStatus::parse("gone"), None);
    }
}
