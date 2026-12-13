use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, sqlx::Type,
)]
#[sqlx(transparent)]
pub struct GroupId(Uuid);

impl GroupId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn nil() -> Self {
        Self(Uuid::nil())
    }
}

impl Default for GroupId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for GroupId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_generate_unique_group_ids() {
        let id1 = GroupId::new();
        let id2 = GroupId::new();

        assert_ne!(id1, id2);
    }

    #[test]
    fn should_preserve_group_id_through_serde_roundtrip() {
        let id = GroupId::new();
        let json = serde_json::to_string(&id).unwrap();
        let back: GroupId = serde_json::from_str(&json).unwrap();

        assert_eq!(id, back);
    }

    #[test]
    fn should_display_group_id_as_uuid() {
        let id = GroupId::new();

        assert!(id.to_string().parse::<Uuid>().is_ok());
    }
}
