use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

/// Entidad que representa un usuario del sistema financiero.
///
/// Este struct cuenta con un builder derivado [`UserBuilder`] generado por
/// [`derive_builder`], con los atributos
/// `#[builder(setter(into, strip_option), default)]`.
///
/// - Los setters aceptan cualquier tipo que se convierta con `.into()`.
/// - Los campos `Option` se desenvuelven automáticamente (`strip_option`).
/// - Todos los campos tienen un valor por defecto (`default`), por lo que no
///   son estrictamente obligatorios en el builder.
///
/// ## Campos principales (recomendado establecer explícitamente)
/// - `id: Uuid` — identificador único del usuario.
/// - `name: String` — nombre del usuario.
/// - `email: String` — correo electrónico.
/// - `hash: String` — contraseña hasheada.
/// - `role: Uuid` — identificador del rol del usuario.
///
/// ## Campos opcionales (con valor por defecto)
/// - `home: Option<Uuid>` — hogar asociado, por defecto `None`.
/// - `created_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `update_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `deleted: bool` — `false`.
///
/// `build()` devuelve `Result<User, BuilderError>`.
///
/// # Example
///
/// ```
/// use domain::entities::{User, UserBuilder};
/// use uuid::Uuid;
///
/// let user = UserBuilder::default()
///     .id(Uuid::new_v4())
///     .name("Juan Pérez")
///     .email("juan@example.com")
///     .hash("hash-seguro")
///     .role(Uuid::new_v4())
///     .build()
///     .expect("User debería construirse correctamente");
///
/// assert_eq!(user.email, "juan@example.com");
/// assert!(!user.deleted);
/// ```
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub home: Option<Uuid>,
    pub hash: String,
    pub role: Uuid,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub update_at: NaiveDateTime,
    pub deleted: bool,
}

impl Default for User {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name: String::new(),
            email: String::new(),
            home: None,
            hash: String::new(),
            role: Uuid::nil(),
            created_at: chrono::Utc::now().naive_utc(),
            update_at: chrono::Utc::now().naive_utc(),
            deleted: false,
        }
    }
}

impl Entity for User {
    fn deleted(&self) -> Option<&bool> {
        Some(&self.deleted)
    }

    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.update_at)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.deleted)
    }
}

impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.email.to_lowercase() == other.email.to_lowercase()
    }
}

impl Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "User {} {} ({}) role: {} Home: {}",
            self.email,
            self.name,
            if self.deleted { "DELETED" } else { "AVAILABLE" },
            self.role,
            self.home.unwrap_or(Uuid::nil())
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn user_builder_all_fields_set() {
        let id = Uuid::now_v7();
        let home_id = Uuid::now_v7();
        let role_id = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let user = UserBuilder::create_empty()
            .id(id)
            .name("Juan Pérez".to_string())
            .email("juan@example.com".to_string())
            .home(home_id)
            .hash("hash123".to_string())
            .role(role_id)
            .created_at(now)
            .update_at(now)
            .deleted(false)
            .build()
            .unwrap();
        assert_eq!(user.id, id);
        assert_eq!(user.name, "Juan Pérez");
        assert_eq!(user.email, "juan@example.com");
        assert_eq!(user.home, Some(home_id));
        assert_eq!(user.hash, "hash123");
        assert_eq!(user.role, role_id);
        assert_eq!(user.created_at, now);
        assert_eq!(user.update_at, now);
        assert!(!user.deleted);
    }

    #[test]
    fn user_builder_optional_fields_use_defaults() {
        let user = UserBuilder::create_empty()
            .name("Usuario mínimo".to_string())
            .email("min@example.com".to_string())
            .hash("hash".to_string())
            .build()
            .unwrap();
        assert_eq!(user.id, Uuid::nil());
        assert_eq!(user.name, "Usuario mínimo");
        assert_eq!(user.email, "min@example.com");
        assert_eq!(user.home, None);
        assert_eq!(user.hash, "hash");
        assert_eq!(user.role, Uuid::nil());
        assert!(!user.deleted);
    }

    #[test]
    fn user_builder_build_returns_result() {
        let result = UserBuilder::create_empty()
            .name("Resultado".to_string())
            .email("r@example.com".to_string())
            .hash("h".to_string())
            .build();
        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.name, "Resultado");
    }

    #[test]
    fn user_builder_setter_chaining() {
        let id = Uuid::now_v7();
        let role_id = Uuid::now_v7();
        let user = UserBuilder::create_empty()
            .id(id)
            .name("Chain".to_string())
            .email("chain@example.com".to_string())
            .hash("h".to_string())
            .role(role_id)
            .deleted(true)
            .build()
            .unwrap();
        assert_eq!(user.id, id);
        assert_eq!(user.name, "Chain");
        assert_eq!(user.role, role_id);
        assert!(user.deleted);
    }

    #[test]
    fn user_builder_exported_from_entities() {
        let mut _builder: UserBuilder = UserBuilder::create_empty();
        let _entity: User = _builder
            .name("Export".to_string())
            .email("e@e.com".to_string())
            .hash("h".to_string())
            .build()
            .unwrap();
        assert_eq!(_entity.name, "Export");
    }
}
