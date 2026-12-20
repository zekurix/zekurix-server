use serde::Deserialize;

use crate::server::pagination::PaginationResponse;

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct MemberResponse {
    pub(super) r#type: String,
    pub(super) id: String,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct GroupResponse {
    pub(crate) id: String,
    pub(super) members: Vec<MemberResponse>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct GroupSummaryResponse {
    pub(crate) id: String,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct GroupSummariesResponse {
    pub(crate) groups: Vec<GroupSummaryResponse>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct PaginatedGroupSummariesResponse {
    pub(super) groups: Vec<GroupSummaryResponse>,
    pub(super) pagination: PaginationResponse,
}
