use super::GroupId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupSummary {
    id: GroupId,
}

impl GroupSummary {
    pub fn from_parts(id: GroupId) -> Self {
        Self { id }
    }

    pub fn id(&self) -> GroupId {
        self.id
    }

    pub fn into_parts(self) -> GroupId {
        self.id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_parts_preserves_the_group_summary_data() {
        let id = GroupId::nil();

        let summary = GroupSummary::from_parts(id);

        assert_eq!(summary.id(), id);
    }

    #[test]
    fn into_parts_moves_the_group_data_out() {
        let id = GroupId::new();

        let summary = GroupSummary::from_parts(id);
        let actual_id = summary.into_parts();

        assert_eq!(actual_id, id);
    }
}
