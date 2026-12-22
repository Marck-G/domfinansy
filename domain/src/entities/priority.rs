use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

/// Entidad que representa un nivel de prioridad para categorías.
///
/// Este struct cuenta con un builder derivado [`PriorityBuilder`] generado por
/// [`derive_builder`], con los atributos
/// `#[builder(setter(into, strip_option), default)]`.
///
/// - Los setters aceptan cualquier tipo que se convierta con `.into()`.
/// - Los campos `Option` se desenvuelven automáticamente (`strip_option`).
/// - Todos los campos tienen un valor por defecto (`default`), por lo que no
///   son estrictamente obligatorios en el builder.
///
/// ## Campos principales (recomendado establecer explícitamente)
/// - `id: Uuid` — identificador único de la prioridad.
/// - `name: String` — nombre de la prioridad.
/// - `level: u8` — nivel numérico de prioridad.
/// - `home: Uuid` — identificador del hogar al que pertenece.
/// - `created_by: Uuid` — identificador del usuario que creó la prioridad.
///
/// ## Campos opcionales (con valor por defecto)
/// - `created_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `updated_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `delete: bool` — `false`.
///
/// `build()` devuelve `Result<Priority, BuilderError>`.
///
/// # Example
///
/// ```
/// use domain::entities::{Priority, PriorityBuilder};
/// use uuid::Uuid;
///
/// let priority = PriorityBuilder::default()
///     .id(Uuid::new_v4())
///     .name("Alta")
///     .level(1)
///     .home(Uuid::new_v4())
///     .created_by(Uuid::new_v4())
///     .build()
///     .expect("Priority debería construirse correctamente");
///
/// assert_eq!(priority.level, 1);
/// ```
#[derive(Debug, Eq, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct Priority {
    pub id: Uuid,
    pub name: String,
    pub level: u8,
    pub home: Uuid,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub updated_at: NaiveDateTime,
    pub created_by: Uuid,
    pub delete: bool,
}

impl Default for Priority {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name: String::new(),
            level: 0,
            home: Uuid::nil(),
            created_at: chrono::Utc::now().naive_utc(),
            updated_at: chrono::Utc::now().naive_utc(),
            created_by: Uuid::nil(),
            delete: false,
        }
    }
}

impl Entity for Priority {
    fn deleted(&self) -> Option<&bool> {
        Some(&self.delete)
    }

    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.updated_at)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.delete)
    }
}

impl PartialEq for Priority {
    fn eq(&self, other: &Self) -> bool {
        self.name.to_lowercase() == other.name.to_lowercase()
            && self.home == other.home
            && self.level == other.level
    }
}

impl Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Priority {} for {} id: {} Level: {} created: {} updated: {} created by: {} {}",
            self.name,
            self.home,
            self.id,
            self.level,
            self.created_at,
            self.updated_at,
            self.created_by,
            if self.delete { "DELETED" } else { "AVAILABLE" }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn priority_builder_all_fields_set() {
        let id = Uuid::now_v7();
        let home = Uuid::now_v7();
        let created_by = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let priority = PriorityBuilder::create_empty()
            .id(id)
            .name("Alta".to_string())
            .level(3)
            .home(home)
            .created_at(now)
            .updated_at(now)
            .created_by(created_by)
            .delete(false)
            .build()
            .unwrap();
        assert_eq!(priority.id, id);
        assert_eq!(priority.name, "Alta");
        assert_eq!(priority.level, 3);
        assert_eq!(priority.home, home);
        assert_eq!(priority.created_at, now);
        assert_eq!(priority.updated_at, now);
        assert_eq!(priority.created_by, created_by);
        assert!(!priority.delete);
    }

    #[test]
    fn priority_builder_optional_fields_use_defaults() {
        let priority = PriorityBuilder::create_empty()
            .name("Baja".to_string())
            .home(Uuid::nil())
            .created_by(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(priority.id, Uuid::nil());
        assert_eq!(priority.name, "Baja");
        assert_eq!(priority.level, 0);
        assert_eq!(priority.home, Uuid::nil());
        assert_eq!(priority.created_by, Uuid::nil());
        assert!(!priority.delete);
    }

    #[test]
    fn priority_builder_build_returns_result() {
        let result = PriorityBuilder::create_empty()
            .name("Resultado".to_string())
            .home(Uuid::nil())
            .created_by(Uuid::nil())
            .build();
        assert!(result.is_ok());
        let priority = result.unwrap();
        assert_eq!(priority.name, "Resultado");
    }

    #[test]
    fn priority_builder_setter_chaining() {
        let id = Uuid::now_v7();
        let home = Uuid::now_v7();
        let priority = PriorityBuilder::create_empty()
            .id(id)
            .name("Encadenado".to_string())
            .level(5)
            .home(home)
            .created_by(Uuid::nil())
            .delete(true)
            .build()
            .unwrap();
        assert_eq!(priority.id, id);
        assert_eq!(priority.name, "Encadenado");
        assert_eq!(priority.level, 5);
        assert_eq!(priority.home, home);
        assert!(priority.delete);
    }

    #[test]
    fn priority_builder_exported_from_entities() {
        let mut _builder: PriorityBuilder = PriorityBuilder::create_empty();
        let _entity: Priority = _builder
            .name("Export".to_string())
            .home(Uuid::nil())
            .created_by(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(_entity.name, "Export");
    }
}
