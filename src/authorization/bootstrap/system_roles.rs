use crate::authorization::RoleId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemRoles {
    pub super_admin: RoleId,
    pub anyone: RoleId,
}
