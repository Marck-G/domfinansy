use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

/// Entidad que representa una categoría de ingresos o egresos.
///
/// Este struct cuenta con un builder derivado [`CategoryBuilder`] generado por
/// [`derive_builder`], con los atributos
/// `#[builder(setter(into, strip_option), default)]`.
///
/// - Los setters aceptan cualquier tipo que se convierta con `.into()`.
/// - Los campos `Option` se desenvuelven automáticamente (`strip_option`).
/// - Todos los campos tienen un valor por defecto (`default`), por lo que no
///   son estrictamente obligatorios en el builder.
///
/// ## Campos principales (recomendado establecer explícitamente)
/// - `id: Uuid` — identificador único de la categoría.
/// - `name: String` — nombre de la categoría.
/// - `created_by: Uuid` — identificador del usuario que creó la categoría.
/// - `home: Uuid` — identificador del hogar al que pertenece.
///
/// ## Campos opcionales (con valor por defecto)
/// - `description: Option<String>` — descripción, por defecto `None`.
/// - `default_priority: Option<Uuid>` — prioridad por defecto, por defecto `None`.
/// - `created_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `updated_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `deleted: bool` — `false`.
///
/// `build()` devuelve `Result<Category, BuilderError>`.
///
/// # Example
///
/// ```
/// use domain::entities::{Category, CategoryBuilder};
/// use uuid::Uuid;
///
/// let category = CategoryBuilder::default()
///     .id(Uuid::new_v4())
///     .name("Alimentación")
///     .created_by(Uuid::new_v4())
///     .home(Uuid::new_v4())
///     .build()
///     .expect("Category debería construirse correctamente");
///
/// assert_eq!(category.name, "Alimentación");
/// ```
#[derive(Clone, Serialize, Deserialize, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub default_priority: Option<Uuid>,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub updated_at: NaiveDateTime,
    pub created_by: Uuid,
    pub home: Uuid,
    pub deleted: bool,
}

impl Default for Category {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name: String::new(),
            description: None,
            default_priority: None,
            created_at: chrono::Utc::now().naive_utc(),
            updated_at: chrono::Utc::now().naive_utc(),
            created_by: Uuid::nil(),
            home: Uuid::nil(),
            deleted: false,
        }
    }
}

impl Entity for Category {
    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.deleted)
    }

    fn deleted(&self) -> Option<&bool> {
        Some(&self.deleted)
    }

    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.updated_at)
    }
}

impl PartialEq for Category {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.home == other.home && self.deleted == other.deleted
    }
}

impl Display for Category {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Category {} ({}) default priority: {} for home: {} ({})",
            self.name,
            self.id,
            self.default_priority.clone().unwrap_or(Uuid::nil()),
            self.home,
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
    fn category_builder_all_fields_set() {
        let id = Uuid::now_v7();
        let created_by = Uuid::now_v7();
        let home_id = Uuid::now_v7();
        let priority_id = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let category = CategoryBuilder::create_empty()
            .id(id)
            .name("Alimentos".to_string())
            .description("Compras de supermercado".to_string())
            .default_priority(priority_id)
            .created_at(now)
            .updated_at(now)
            .created_by(created_by)
            .home(home_id)
            .deleted(false)
            .build()
            .unwrap();
        assert_eq!(category.id, id);
        assert_eq!(category.name, "Alimentos");
        assert_eq!(
            category.description,
            Some("Compras de supermercado".to_string())
        );
        assert_eq!(category.default_priority, Some(priority_id));
        assert_eq!(category.created_at, now);
        assert_eq!(category.updated_at, now);
        assert_eq!(category.created_by, created_by);
        assert_eq!(category.home, home_id);
        assert!(!category.deleted);
    }

    #[test]
    fn category_builder_optional_fields_use_defaults() {
        let category = CategoryBuilder::create_empty()
            .name("Sin descripcion".to_string())
            .created_by(Uuid::nil())
            .home(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(category.id, Uuid::nil());
        assert_eq!(category.name, "Sin descripcion");
        assert_eq!(category.description, None);
        assert_eq!(category.default_priority, None);
        assert_eq!(category.created_by, Uuid::nil());
        assert_eq!(category.home, Uuid::nil());
        assert!(!category.deleted);
    }

    #[test]
    fn category_builder_build_returns_result() {
        let result = CategoryBuilder::create_empty()
            .name("Resultado".to_string())
            .created_by(Uuid::nil())
            .home(Uuid::nil())
            .build();
        assert!(result.is_ok());
        let category = result.unwrap();
        assert_eq!(category.name, "Resultado");
    }

    #[test]
    fn category_builder_setter_chaining() {
        let id = Uuid::now_v7();
        let home_id = Uuid::now_v7();
        let category = CategoryBuilder::create_empty()
            .id(id)
            .name("Encadenado".to_string())
            .description("desc".to_string())
            .home(home_id)
            .created_by(Uuid::nil())
            .deleted(true)
            .build()
            .unwrap();
        assert_eq!(category.id, id);
        assert_eq!(category.name, "Encadenado");
        assert_eq!(category.home, home_id);
        assert!(category.deleted);
    }

    #[test]
    fn category_builder_exported_from_entities() {
        let mut _builder: CategoryBuilder = CategoryBuilder::create_empty();
        let _entity: Category = _builder
            .name("Export".to_string())
            .created_by(Uuid::nil())
            .home(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(_entity.name, "Export");
    }
}
