use serde::Serialize;

use crate::router::{Page, PaginationResponse};

use super::{Group, GroupId, GroupSummary, MemberId};

#[warn(unused)]
#[derive(Serialize)]
pub struct GroupResponse {
    id: GroupId,
    members: Vec<MemberId>,
}

impl From<Group> for GroupResponse {
    fn from(group: Group) -> Self {
        let (id, members) = group.into_parts();

        Self { id, members }
    }
}

#[derive(Serialize)]
pub struct GroupSummaryResponse {
    id: GroupId,
}

impl From<GroupSummary> for GroupSummaryResponse {
    fn from(group: GroupSummary) -> Self {
        Self {
            id: group.into_parts(),
        }
    }
}

#[derive(Serialize)]
pub struct GroupSummariesResponse {
    groups: Vec<GroupSummaryResponse>,
}

impl From<Vec<GroupSummary>> for GroupSummariesResponse {
    fn from(groups: Vec<GroupSummary>) -> Self {
        Self {
            groups: groups.into_iter().map(Into::into).collect(),
        }
    }
}

#[warn(unused)]
#[derive(Serialize)]
pub struct PaginatedGroupSummariesResponse {
    groups: Vec<GroupSummaryResponse>,
    pagination: PaginationResponse,
}

impl From<Page<GroupSummary>> for PaginatedGroupSummariesResponse {
    fn from(page: Page<GroupSummary>) -> Self {
        Self {
            groups: page.items.into_iter().map(Into::into).collect(),
            pagination: PaginationResponse::new(page.pagination, page.total),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::router::Pagination;
    use crate::user::UserId;

    use super::*;

    #[test]
    fn should_convert_group_to_group_response() {
        let id = GroupId::new();
        let members = vec![
            MemberId::User(UserId::new()),
            MemberId::Group(GroupId::new()),
        ];
        let group = Group::from_parts(id, members.clone());

        let response = GroupResponse::from(group);

        assert_eq!(response.id, id);
        assert_eq!(response.members, members);
    }

    #[test]
    fn should_convert_group_summary_to_group_summary_response() {
        let id = GroupId::new();
        let summary = GroupSummary::from_parts(id);

        let response = GroupSummaryResponse::from(summary);

        assert_eq!(response.id, id);
    }

    #[test]
    fn should_convert_group_summaries_to_group_summaries_response() {
        let first_id = GroupId::new();
        let second_id = GroupId::new();
        let summaries = vec![
            GroupSummary::from_parts(first_id),
            GroupSummary::from_parts(second_id),
        ];

        let response = GroupSummariesResponse::from(summaries);

        assert_eq!(response.groups.len(), 2);
        assert_eq!(response.groups[0].id, first_id);
        assert_eq!(response.groups[1].id, second_id);
    }

    #[test]
    fn should_convert_empty_group_summaries_to_empty_response() {
        let response = GroupSummariesResponse::from(Vec::new());

        assert!(response.groups.is_empty());
    }

    #[test]
    fn should_convert_page_to_paginated_group_summaries_response() {
        let first_id = GroupId::new();
        let second_id = GroupId::new();
        let summaries = vec![
            GroupSummary::from_parts(first_id),
            GroupSummary::from_parts(second_id),
        ];
        let pagination = Pagination {
            limit: 25,
            offset: 0,
        };

        let response = PaginatedGroupSummariesResponse::from(Page::new(summaries, pagination, 2));

        assert_eq!(response.groups.len(), 2);
        assert_eq!(response.groups[0].id, first_id);
        assert_eq!(response.groups[1].id, second_id);
        assert_eq!(response.pagination.limit, 25);
        assert_eq!(response.pagination.offset, 0);
        assert_eq!(response.pagination.total, 2);
    }
}
