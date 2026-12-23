use std::fmt::Display;

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::entities::Entity;

/// Entidad que representa un hogar o unidad familiar en el sistema financiero.
///
/// Este struct cuenta con un builder derivado [`HomeBuilder`] generado por
/// [`derive_builder`], con los atributos
/// `#[builder(setter(into, strip_option), default)]`.
///
/// - Los setters aceptan cualquier tipo que se convierta con `.into()`.
/// - Los campos `Option` se desenvuelven automáticamente (`strip_option`).
/// - Todos los campos tienen un valor por defecto (`default`), por lo que no
///   son estrictamente obligatorios en el builder.
///
/// ## Campos principales (recomendado establecer explícitamente)
/// - `id: Uuid` — identificador único del hogar.
/// - `name: String` — nombre del hogar.
///
/// ## Campos con valor por defecto automático
/// - `created_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `updated_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `deleted: bool` — `false`.
///
/// ## Corrección de bug
/// El builder derivado ya no contiene el error histórico en el que asignar
/// `created_at` escribía también en `updated_at`. Ambos campos son
/// independientes y se inicializan correctamente con sus propios valores por
/// defecto.
///
/// `build()` devuelve `Result<Home, BuilderError>`.
///
/// # Example
///
/// ```
/// use domain::entities::{Home, HomeBuilder};
/// use uuid::Uuid;
///
/// let home = HomeBuilder::default()
///     .id(Uuid::new_v4())
///     .name("Mi Hogar")
///     .build()
///     .expect("Home debería construirse correctamente");
///
/// assert_eq!(home.name, "Mi Hogar");
/// assert!(!home.deleted);
/// ```
#[derive(Deserialize, Serialize, Clone, Builder, ToSchema)]
#[builder(setter(into, strip_option), default)]
pub struct Home {
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000")]
    pub id: Uuid,

    #[schema(example = "My Home")]
    pub name: String,

    #[builder(default = "chrono::Utc::now().naive_utc()")]
    #[schema(example = "2026-12-22T22:30:00")]
    pub created_at: NaiveDateTime,

    #[builder(default = "chrono::Utc::now().naive_utc()")]
    #[schema(example = "2026-12-22T22:30:00")]
    pub updated_at: NaiveDateTime,

    #[schema(example = false)]
    pub deleted: bool,
}

impl Default for Home {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name: String::new(),
            created_at: Utc::now().naive_utc(),
            updated_at: Utc::now().naive_utc(),
            deleted: false,
        }
    }
}

impl PartialEq for Home {
    fn eq(&self, other: &Self) -> bool {
        self.name.to_lowercase() == other.name.to_lowercase()
    }
}

impl Entity for Home {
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

impl Display for Home {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "HOME {} id: {} Created: {} Updated: {}",
            self.name, self.id, self.created_at, self.updated_at
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn home_builder_all_fields_set() {
        let id = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let home = HomeBuilder::create_empty()
            .id(id)
            .name("Mi Casa".to_string())
            .created_at(now)
            .updated_at(now)
            .deleted(false)
            .build()
            .unwrap();
        assert_eq!(home.id, id);
        assert_eq!(home.name, "Mi Casa");
        assert_eq!(home.created_at, now);
        assert_eq!(home.updated_at, now);
        assert!(!home.deleted);
    }

    #[test]
    fn home_builder_optional_fields_use_defaults() {
        let home = HomeBuilder::create_empty()
            .name("Casa por defecto".to_string())
            .build()
            .unwrap();
        assert_eq!(home.id, Uuid::nil());
        assert_eq!(home.name, "Casa por defecto");
        assert!(!home.deleted);
    }

    #[test]
    fn home_builder_build_returns_result() {
        let result = HomeBuilder::create_empty()
            .name("Resultado".to_string())
            .build();
        assert!(result.is_ok());
        let home = result.unwrap();
        assert_eq!(home.name, "Resultado");
    }

    #[test]
    fn home_builder_created_at_not_in_updated_at() {
        let created = Utc::now().naive_utc();
        let updated = created + chrono::Duration::seconds(10);
        let home = HomeBuilder::create_empty()
            .name("Bug check".to_string())
            .created_at(created)
            .updated_at(updated)
            .build()
            .unwrap();
        assert_eq!(home.created_at, created);
        assert_eq!(home.updated_at, updated);
        assert_ne!(home.created_at, home.updated_at);
    }

    #[test]
    fn home_builder_setter_chaining() {
        let id = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let home = HomeBuilder::create_empty()
            .id(id)
            .name("Encadenado".to_string())
            .created_at(now)
            .updated_at(now)
            .deleted(true)
            .build()
            .unwrap();
        assert_eq!(home.id, id);
        assert_eq!(home.name, "Encadenado");
        assert_eq!(home.created_at, now);
        assert!(home.deleted);
    }

    #[test]
    fn home_builder_exported_from_entities() {
        let mut _builder: HomeBuilder = HomeBuilder::create_empty();
        let _entity: Home = _builder.name("Export".to_string()).build().unwrap();
        assert_eq!(_entity.name, "Export");
    }
}
