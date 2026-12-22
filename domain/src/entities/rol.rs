use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

/// Entidad que representa un rol de usuario en el sistema.
///
/// Este struct cuenta con un builder derivado [`RoleBuilder`] generado por
/// [`derive_builder`], con los atributos
/// `#[builder(setter(into, strip_option), default)]`.
///
/// - Los setters aceptan cualquier tipo que se convierta con `.into()`.
/// - Los campos `Option` se desenvuelven automáticamente (`strip_option`).
/// - Todos los campos tienen un valor por defecto (`default`), por lo que no
///   son estrictamente obligatorios en el builder.
///
/// ## Campos principales (recomendado establecer explícitamente)
/// - `id: Uuid` — identificador único del rol.
/// - `name: String` — nombre del rol.
///
/// ## Campos opcionales (con valor por defecto)
/// - `created_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `delete: bool` — `false`.
///
/// `build()` devuelve `Result<Role, BuilderError>`.
///
/// # Example
///
/// ```
/// use domain::entities::{Role, RoleBuilder};
/// use uuid::Uuid;
///
/// let role = RoleBuilder::default()
///     .id(Uuid::new_v4())
///     .name("Administrador")
///     .build()
///     .expect("Role debería construirse correctamente");
///
/// assert_eq!(role.name, "Administrador");
/// ```
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct Role {
    pub id: Uuid,
    pub name: String,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    pub delete: bool,
}

impl Default for Role {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name: String::new(),
            created_at: chrono::Utc::now().naive_utc(),
            delete: false,
        }
    }
}

impl Entity for Role {
    fn deleted(&self) -> Option<&bool> {
        Some(&self.delete)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.delete)
    }
}

impl PartialEq for Role {
    fn eq(&self, other: &Self) -> bool {
        self.name.to_lowercase() == other.name.to_lowercase()
    }
}

impl Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ROLE {} id:{} Created: {}",
            self.name, self.id, self.created_at
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn role_builder_all_fields_set() {
        let id = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let role = RoleBuilder::create_empty()
            .id(id)
            .name("Administrador".to_string())
            .created_at(now)
            .delete(false)
            .build()
            .unwrap();
        assert_eq!(role.id, id);
        assert_eq!(role.name, "Administrador");
        assert_eq!(role.created_at, now);
        assert!(!role.delete);
    }

    #[test]
    fn role_builder_optional_fields_use_defaults() {
        let role = RoleBuilder::create_empty()
            .name("Usuario".to_string())
            .build()
            .unwrap();
        assert_eq!(role.id, Uuid::nil());
        assert_eq!(role.name, "Usuario");
        assert!(!role.delete);
    }

    #[test]
    fn role_builder_build_returns_result() {
        let result = RoleBuilder::create_empty()
            .name("Resultado".to_string())
            .build();
        assert!(result.is_ok());
        let role = result.unwrap();
        assert_eq!(role.name, "Resultado");
    }

    #[test]
    fn role_builder_setter_chaining() {
        let id = Uuid::now_v7();
        let role = RoleBuilder::create_empty()
            .id(id)
            .name("Encadenado".to_string())
            .delete(true)
            .build()
            .unwrap();
        assert_eq!(role.id, id);
        assert_eq!(role.name, "Encadenado");
        assert!(role.delete);
    }

    #[test]
    fn role_builder_exported_from_entities() {
        let mut _builder: RoleBuilder = RoleBuilder::create_empty();
        let _entity: Role = _builder
            .name("Export".to_string())
            .build()
            .unwrap();
        assert_eq!(_entity.name, "Export");
    }
}
