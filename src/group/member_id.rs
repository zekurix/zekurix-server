use std::fmt;

use serde::{Deserialize, Serialize};

use crate::group::GroupId;
use crate::user::UserId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "id", rename_all = "lowercase")]
pub enum MemberId {
    Group(GroupId),
    User(UserId),
}

impl MemberId {
    pub fn is_group(&self) -> bool {
        matches!(self, MemberId::Group(_))
    }

    pub fn is_user(&self) -> bool {
        matches!(self, MemberId::User(_))
    }

    pub fn as_group(&self) -> Option<GroupId> {
        match self {
            MemberId::Group(id) => Some(*id),
            MemberId::User(_) => None,
        }
    }

    pub fn as_user(&self) -> Option<UserId> {
        match self {
            MemberId::Group(_) => None,
            MemberId::User(id) => Some(*id),
        }
    }
}

impl fmt::Display for MemberId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MemberId::User(id) => write!(f, "user:{}", id),
            MemberId::Group(id) => write!(f, "group:{}", id),
        }
    }
}

impl From<UserId> for MemberId {
    fn from(id: UserId) -> Self {
        MemberId::User(id)
    }
}

impl From<GroupId> for MemberId {
    fn from(id: GroupId) -> Self {
        MemberId::Group(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn should_identify_a_group_member() {
        let member = MemberId::from(GroupId::new());

        assert!(member.is_group());
        assert!(!member.is_user());
    }

    #[test]
    fn should_identify_a_user_member() {
        let member = MemberId::from(UserId::new());

        assert!(member.is_user());
        assert!(!member.is_group());
    }

    #[test]
    fn should_return_group_id_only_for_a_group_member() {
        let group_id = GroupId::new();

        assert_eq!(MemberId::from(group_id).as_group(), Some(group_id));
        assert_eq!(MemberId::from(UserId::new()).as_group(), None);
    }

    #[test]
    fn should_return_user_id_only_for_a_user_member() {
        let user_id = UserId::new();

        assert_eq!(MemberId::from(user_id).as_user(), Some(user_id));
        assert_eq!(MemberId::from(GroupId::new()).as_user(), None);
    }

    #[test]
    fn should_display_a_group_member() {
        let group_id = GroupId::new();
        let member = MemberId::from(group_id);

        assert_eq!(member.to_string(), format!("group:{group_id}"));
    }

    #[test]
    fn should_display_a_user_member() {
        let user_id = UserId::new();
        let member = MemberId::from(user_id);

        assert_eq!(member.to_string(), format!("user:{user_id}"));
    }

    #[test]
    fn should_serialize_a_group_member_with_type_and_id_fields() {
        let group_id = GroupId::new();
        let member = MemberId::from(group_id);

        let json = serde_json::to_value(member).unwrap();

        assert_eq!(
            json,
            json!({
                "type": "group",
                "id": group_id.to_string(),
            })
        );
    }

    #[test]
    fn should_serialize_a_user_member_with_type_and_id_fields() {
        let user_id = UserId::new();
        let member = MemberId::from(user_id);

        let json = serde_json::to_value(member).unwrap();

        assert_eq!(
            json,
            json!({
                "type": "user",
                "id": user_id.to_string(),
            })
        );
    }

    #[test]
    fn should_round_trip_a_group_member_through_json() {
        let member = MemberId::from(GroupId::new());

        let serialized = serde_json::to_string(&member).unwrap();
        let deserialized: MemberId = serde_json::from_str(&serialized).unwrap();

        assert_eq!(deserialized, member);
    }

    #[test]
    fn should_round_trip_a_user_member_through_json() {
        let member = MemberId::from(UserId::new());

        let serialized = serde_json::to_string(&member).unwrap();
        let deserialized: MemberId = serde_json::from_str(&serialized).unwrap();

        assert_eq!(deserialized, member);
    }
}
