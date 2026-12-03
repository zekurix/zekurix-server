use crate::authorization::Role;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltinRoles {
    pub super_admin: Role,
    pub anyone: Role,
}
