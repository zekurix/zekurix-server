use std::collections::HashSet;

use crate::error::{Error, Result};

use super::id::GroupId;
use super::member_id::MemberId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    id: GroupId,
    members: Vec<MemberId>,
}

impl Group {
    pub fn new(members: Vec<MemberId>) -> Self {
        Self {
            id: GroupId::new(),
            members,
        }
    }

    pub fn try_new(members: Vec<MemberId>) -> Result<Self> {
        Self::validate_unique_members(&members)?;
        Ok(Self::new(members))
    }

    pub fn from_parts(id: GroupId, members: Vec<MemberId>) -> Self {
        Self { id, members }
    }

    pub fn try_from_parts(id: GroupId, members: Vec<MemberId>) -> Result<Self> {
        Self::validate_unique_members(&members)?;
        Ok(Self::from_parts(id, members))
    }

    pub fn id(&self) -> GroupId {
        self.id
    }

    pub fn members(&self) -> &[MemberId] {
        &self.members
    }

    pub fn into_parts(self) -> (GroupId, Vec<MemberId>) {
        (self.id, self.members)
    }

    fn validate_unique_members(members: &[MemberId]) -> Result<()> {
        let mut seen = HashSet::with_capacity(members.len());

        for member in members {
            if !seen.insert(*member) {
                return Err(Error::DuplicateMember(*member));
            }
        }

        Ok(())
    }
}

impl Default for Group {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::user::UserId;

    #[test]
    fn new_generates_a_group_with_the_requested_members() {
        let member = MemberId::User(UserId::new());

        let group = Group::new(vec![member]);

        assert_ne!(group.id(), GroupId::nil());
        assert_eq!(group.members(), &[member]);
    }

    #[test]
    fn new_generates_different_ids_for_each_group() {
        let group1 = Group::new(Vec::new());
        let group2 = Group::new(Vec::new());

        assert_ne!(group1.id(), group2.id());
    }

    #[test]
    fn try_new_creates_a_group_with_unique_members() {
        let user_id = UserId::new();
        let nested_group_id = GroupId::new();

        let group = Group::try_new(vec![
            MemberId::User(user_id),
            MemberId::Group(nested_group_id),
        ])
        .unwrap();

        assert_eq!(group.members().len(), 2);
        assert_ne!(group.id(), GroupId::nil());
    }

    #[test]
    fn try_new_accepts_no_members() {
        let group = Group::try_new(Vec::new()).unwrap();

        assert!(group.members().is_empty());
    }

    #[test]
    fn try_new_rejects_duplicate_members() {
        let member = MemberId::User(UserId::new());

        let result = Group::try_new(vec![member, member]);

        assert!(matches!(
            result,
            Err(Error::DuplicateMember(duplicate)) if duplicate == member
        ));
    }

    #[test]
    fn from_parts_preserves_the_group_data() {
        let id = GroupId::nil();
        let member = MemberId::Group(GroupId::new());

        let group = Group::from_parts(id, vec![member]);

        assert_eq!(group.id(), id);
        assert_eq!(group.members(), &[member]);
    }

    #[test]
    fn try_from_parts_preserves_group_data_with_unique_members() {
        let id = GroupId::nil();
        let member = MemberId::User(UserId::new());

        let group = Group::try_from_parts(id, vec![member]).unwrap();

        assert_eq!(group.id(), id);
        assert_eq!(group.members(), &[member]);
    }

    #[test]
    fn try_from_parts_rejects_duplicate_members() {
        let member = MemberId::Group(GroupId::new());

        let result = Group::try_from_parts(GroupId::nil(), vec![member, member]);

        assert!(matches!(
            result,
            Err(Error::DuplicateMember(duplicate)) if duplicate == member
        ));
    }

    #[test]
    fn default_creates_an_empty_group() {
        let group = Group::default();

        assert_ne!(group.id(), GroupId::nil());
        assert!(group.members().is_empty());
    }

    #[test]
    fn into_parts_moves_the_group_data_out() {
        let id = GroupId::new();
        let member = MemberId::Group(GroupId::new());

        let group = Group::from_parts(id, vec![member]);
        let (actual_id, actual_members) = group.into_parts();

        assert_eq!(actual_id, id);
        assert_eq!(actual_members, vec![member]);
    }
}
