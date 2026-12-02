use crate::authorization::RoleId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltinRoles {
    pub super_admin: RoleId,
    pub anyone: RoleId,
}
