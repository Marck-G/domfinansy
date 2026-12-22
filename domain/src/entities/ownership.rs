use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

/// Entidad que representa la propiedad de un usuario sobre un hogar.
///
/// Este struct cuenta con un builder derivado [`OwnershipBuilder`] generado por
/// [`derive_builder`], con los atributos
/// `#[builder(setter(into, strip_option), default)]`.
///
/// - Los setters aceptan cualquier tipo que se convierta con `.into()`.
/// - Los campos `Option` se desenvuelven automáticamente (`strip_option`).
/// - Todos los campos tienen un valor por defecto (`default`), por lo que no
///   son estrictamente obligatorios en el builder.
///
/// ## Campos principales (recomendado establecer explícitamente)
/// - `user: Uuid` — identificador del usuario.
/// - `home: Uuid` — identificador del hogar.
///
/// ## Campos opcionales (con valor por defecto)
/// - `ingress_date: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `created_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `updated_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `deleted: bool` — `false`.
///
/// `build()` devuelve `Result<Ownership, BuilderError>`.
///
/// # Example
///
/// ```
/// use domain::entities::{Ownership, OwnershipBuilder};
/// use uuid::Uuid;
///
/// let ownership = OwnershipBuilder::default()
///     .user(Uuid::new_v4())
///     .home(Uuid::new_v4())
///     .build()
///     .expect("Ownership debería construirse correctamente");
///
/// assert!(!ownership.deleted);
/// ```
#[derive(Clone, Serialize, Deserialize, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct Ownership {
    pub user: Uuid,
    pub home: Uuid,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub ingress_date: NaiveDateTime,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub updated_at: NaiveDateTime,
    pub deleted: bool,
}

impl Default for Ownership {
    fn default() -> Self {
        Self {
            user: Uuid::nil(),
            home: Uuid::nil(),
            ingress_date: chrono::Utc::now().naive_utc(),
            created_at: chrono::Utc::now().naive_utc(),
            updated_at: chrono::Utc::now().naive_utc(),
            deleted: false,
        }
    }
}

impl Entity for Ownership {
    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.updated_at)
    }

    fn deleted(&self) -> Option<&bool> {
        Some(&self.deleted)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.deleted)
    }
}

impl PartialEq for Ownership {
    fn eq(&self, other: &Self) -> bool {
        self.user == other.user && self.home == other.home
    }
}

impl Display for Ownership {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Ownership {} to home {} at {} is {}",
            self.user,
            self.home,
            self.ingress_date,
            if self.deleted { "DELETED" } else { "AVAILABLE" }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn ownership_builder_all_fields_set() {
        let user = Uuid::now_v7();
        let home = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let ownership = OwnershipBuilder::create_empty()
            .user(user)
            .home(home)
            .ingress_date(now)
            .created_at(now)
            .updated_at(now)
            .deleted(false)
            .build()
            .unwrap();
        assert_eq!(ownership.user, user);
        assert_eq!(ownership.home, home);
        assert_eq!(ownership.ingress_date, now);
        assert_eq!(ownership.created_at, now);
        assert_eq!(ownership.updated_at, now);
        assert!(!ownership.deleted);
    }

    #[test]
    fn ownership_builder_optional_fields_use_defaults() {
        let ownership = OwnershipBuilder::create_empty()
            .user(Uuid::nil())
            .home(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(ownership.user, Uuid::nil());
        assert_eq!(ownership.home, Uuid::nil());
        assert!(!ownership.deleted);
    }

    #[test]
    fn ownership_builder_build_returns_result() {
        let result = OwnershipBuilder::create_empty()
            .user(Uuid::nil())
            .home(Uuid::nil())
            .build();
        assert!(result.is_ok());
        let ownership = result.unwrap();
        assert_eq!(ownership.user, Uuid::nil());
    }

    #[test]
    fn ownership_builder_setter_chaining() {
        let user = Uuid::now_v7();
        let home = Uuid::now_v7();
        let ownership = OwnershipBuilder::create_empty()
            .user(user)
            .home(home)
            .deleted(true)
            .build()
            .unwrap();
        assert_eq!(ownership.user, user);
        assert_eq!(ownership.home, home);
        assert!(ownership.deleted);
    }

    #[test]
    fn ownership_builder_exported_from_entities() {
        let mut _builder: OwnershipBuilder = OwnershipBuilder::create_empty();
        let _entity: Ownership = _builder
            .user(Uuid::nil())
            .home(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(_entity.user, Uuid::nil());
    }
}
