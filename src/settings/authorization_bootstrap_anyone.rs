use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::authorization::Permission;
use crate::error::{Error, Result};

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct AnyoneSettings {
    pub permissions: Vec<Permission>,
}

impl AnyoneSettings {
    pub fn validate(&self) -> Result<()> {
        let mut seen = HashSet::new();

        for permission in &self.permissions {
            if !seen.insert(*permission) {
                return Err(Error::InvalidSettings {
                    setting: "authorization.bootstrap.anyone.permissions".into(),
                    reason: format!("permission '{permission}' is duplicated"),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_string_permissions() {
        let settings = serde_json::from_str::<AnyoneSettings>(
            r#"{"permissions":["roles:read","users:read"]}"#,
        )
        .unwrap();

        assert_eq!(
            settings.permissions,
            vec![Permission::RolesRead, Permission::UsersRead]
        );
    }

    #[test]
    fn fails_to_deserialize_an_invalid_string_permission() {
        let result =
            serde_json::from_str::<AnyoneSettings>(r#"{"permissions":["permissions:invalid"]}"#);

        assert!(result.is_err());
    }

    #[test]
    fn validate_succeeds_when_permissions_are_empty() {
        let settings = AnyoneSettings::default();

        assert!(settings.validate().is_ok());
    }

    #[test]
    fn validate_succeeds_when_permissions_are_unique() {
        let settings = AnyoneSettings {
            permissions: vec![Permission::RolesRead, Permission::UsersRead],
        };

        assert!(settings.validate().is_ok());
    }

    #[test]
    fn validate_fails_when_a_permission_is_duplicated() {
        let settings = AnyoneSettings {
            permissions: vec![
                Permission::RolesRead,
                Permission::UsersRead,
                Permission::RolesRead,
            ],
        };

        assert!(matches!(
            settings.validate(),
            Err(Error::InvalidSettings { setting, reason })
                if setting == "authorization.bootstrap.anyone.permissions"
                    && reason == "permission 'roles:read' is duplicated"
        ));
    }
}
