use serde::{Deserialize, Serialize};

use crate::error::Result;

use super::AnyoneSettings;
use super::SuperAdminSettings;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct BootstrapSettings {
    pub super_admin: Option<SuperAdminSettings>,
    pub anyone: Option<AnyoneSettings>,
}

impl BootstrapSettings {
    pub fn validate(&self, allowed_issuers: &[String]) -> Result<()> {
        if let Some(super_admin) = &self.super_admin {
            super_admin.validate(allowed_issuers)?;
        }

        if let Some(anyone) = &self.anyone {
            anyone.validate()?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authorization::Permission;
    use crate::error::Error;

    #[test]
    fn validate_succeeds_when_bootstrap_is_empty() {
        let settings = BootstrapSettings::default();

        assert!(settings.validate(&[]).is_ok());
    }

    #[test]
    fn validate_succeeds_when_super_admin_is_valid() {
        let settings = BootstrapSettings {
            super_admin: Some(SuperAdminSettings {
                issuer: "https://auth.example.com/my-issuer".into(),
                subject: "admin".into(),
            }),
            anyone: None,
        };
        let allowed_issuers = vec!["https://auth.example.com/my-issuer".into()];

        assert!(settings.validate(&allowed_issuers).is_ok());
    }

    #[test]
    fn validate_succeeds_when_anyone_is_valid() {
        let settings = BootstrapSettings {
            super_admin: None,
            anyone: Some(AnyoneSettings {
                permissions: vec![Permission::RolesRead],
            }),
        };

        assert!(settings.validate(&[]).is_ok());
    }

    #[test]
    fn validate_succeeds_when_both_settings_are_valid() {
        let settings = BootstrapSettings {
            super_admin: Some(SuperAdminSettings {
                issuer: "https://auth.example.com/my-issuer".into(),
                subject: "admin".into(),
            }),
            anyone: Some(AnyoneSettings {
                permissions: vec![Permission::RolesRead],
            }),
        };
        let allowed_issuers = vec!["https://auth.example.com/my-issuer".into()];

        assert!(settings.validate(&allowed_issuers).is_ok());
    }

    #[test]
    fn validate_fails_when_super_admin_is_invalid() {
        let settings = BootstrapSettings {
            super_admin: Some(SuperAdminSettings {
                issuer: String::new(),
                subject: "admin".into(),
            }),
            anyone: None,
        };

        let result = settings.validate(&[]);
        assert!(matches!(result, Err(Error::InvalidSettings { .. })));
    }

    #[test]
    fn validate_fails_when_anyone_is_invalid() {
        let settings = BootstrapSettings {
            super_admin: None,
            anyone: Some(AnyoneSettings {
                permissions: vec![Permission::RolesRead, Permission::RolesRead],
            }),
        };

        assert!(matches!(
            settings.validate(&[]),
            Err(Error::InvalidSettings { setting, .. })
                if setting == "authorization.bootstrap.anyone.permissions"
        ));
    }
}
