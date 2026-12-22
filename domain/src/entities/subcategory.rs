use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

/// Entidad que representa una subcategoría de ingresos o egresos.
///
/// Este struct cuenta con un builder derivado [`SubcategoryBuilder`] generado
/// por [`derive_builder`], con los atributos
/// `#[builder(setter(into, strip_option), default)]`.
///
/// - Los setters aceptan cualquier tipo que se convierta con `.into()`.
/// - Los campos `Option` se desenvuelven automáticamente (`strip_option`).
/// - Todos los campos tienen un valor por defecto (`default`), por lo que no
///   son estrictamente obligatorios en el builder.
///
/// ## Campos principales (recomendado establecer explícitamente)
/// - `id: Uuid` — identificador único de la subcategoría.
/// - `name: String` — nombre de la subcategoría.
/// - `descriptions: String` — descripción de la subcategoría.
/// - `parent: Uuid` — identificador de la categoría padre.
/// - `home: Uuid` — identificador del hogar al que pertenece.
/// - `created_by: Uuid` — identificador del usuario que creó la subcategoría.
///
/// ## Campos opcionales (con valor por defecto)
/// - `created_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `updated_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `deleted: bool` — `false`.
///
/// `build()` devuelve `Result<Subcategory, BuilderError>`.
///
/// # Example
///
/// ```
/// use domain::entities::{Subcategory, SubcategoryBuilder};
/// use uuid::Uuid;
///
/// let subcategory = SubcategoryBuilder::default()
///     .id(Uuid::new_v4())
///     .name("Supermercados")
///     .descriptions("Compras de alimentos y artículos de primera necesidad")
///     .parent(Uuid::new_v4())
///     .home(Uuid::new_v4())
///     .created_by(Uuid::new_v4())
///     .build()
///     .expect("Subcategory debería construirse correctamente");
///
/// assert_eq!(subcategory.name, "Supermercados");
/// ```
#[derive(Clone, Serialize, Deserialize, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct Subcategory {
    pub id: Uuid,
    pub name: String,
    pub descriptions: String,
    pub parent: Uuid,
    pub home: Uuid,
    pub created_by: Uuid,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub updated_at: NaiveDateTime,
    pub deleted: bool,
}

impl Default for Subcategory {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name: String::new(),
            descriptions: String::new(),
            parent: Uuid::nil(),
            home: Uuid::nil(),
            created_by: Uuid::nil(),
            created_at: chrono::Utc::now().naive_utc(),
            updated_at: chrono::Utc::now().naive_utc(),
            deleted: false,
        }
    }
}

impl Entity for Subcategory {
    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.updated_at)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.deleted)
    }

    fn deleted(&self) -> Option<&bool> {
        Some(&self.deleted)
    }
}

impl PartialEq for Subcategory {
    fn eq(&self, other: &Self) -> bool {
        self.name.to_lowercase() == other.name.to_lowercase()
            && self.parent == other.parent
            && self.home == other.home
            && self.deleted == other.deleted
    }
}

impl Display for Subcategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Subcategory {} ({}) of {} for home {} {}",
            self.name,
            self.id,
            self.parent,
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
    fn subcategory_builder_all_fields_set() {
        let id = Uuid::now_v7();
        let parent = Uuid::now_v7();
        let home = Uuid::now_v7();
        let created_by = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let subcategory = SubcategoryBuilder::create_empty()
            .id(id)
            .name("Lacteos".to_string())
            .descriptions("Productos lácteos".to_string())
            .parent(parent)
            .home(home)
            .created_by(created_by)
            .created_at(now)
            .updated_at(now)
            .deleted(false)
            .build()
            .unwrap();
        assert_eq!(subcategory.id, id);
        assert_eq!(subcategory.name, "Lacteos");
        assert_eq!(subcategory.descriptions, "Productos lácteos");
        assert_eq!(subcategory.parent, parent);
        assert_eq!(subcategory.home, home);
        assert_eq!(subcategory.created_by, created_by);
        assert_eq!(subcategory.created_at, now);
        assert_eq!(subcategory.updated_at, now);
        assert!(!subcategory.deleted);
    }

    #[test]
    fn subcategory_builder_optional_fields_use_defaults() {
        let subcategory = SubcategoryBuilder::create_empty()
            .name("Sin descripcion".to_string())
            .descriptions("".to_string())
            .parent(Uuid::nil())
            .home(Uuid::nil())
            .created_by(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(subcategory.id, Uuid::nil());
        assert_eq!(subcategory.name, "Sin descripcion");
        assert_eq!(subcategory.descriptions, "");
        assert_eq!(subcategory.parent, Uuid::nil());
        assert_eq!(subcategory.home, Uuid::nil());
        assert_eq!(subcategory.created_by, Uuid::nil());
        assert!(!subcategory.deleted);
    }

    #[test]
    fn subcategory_builder_build_returns_result() {
        let result = SubcategoryBuilder::create_empty()
            .name("Resultado".to_string())
            .descriptions("".to_string())
            .parent(Uuid::nil())
            .home(Uuid::nil())
            .created_by(Uuid::nil())
            .build();
        assert!(result.is_ok());
        let subcategory = result.unwrap();
        assert_eq!(subcategory.name, "Resultado");
    }

    #[test]
    fn subcategory_builder_setter_chaining() {
        let id = Uuid::now_v7();
        let parent = Uuid::now_v7();
        let home = Uuid::now_v7();
        let subcategory = SubcategoryBuilder::create_empty()
            .id(id)
            .name("Encadenado".to_string())
            .descriptions("desc".to_string())
            .parent(parent)
            .home(home)
            .created_by(Uuid::nil())
            .deleted(true)
            .build()
            .unwrap();
        assert_eq!(subcategory.id, id);
        assert_eq!(subcategory.name, "Encadenado");
        assert_eq!(subcategory.parent, parent);
        assert_eq!(subcategory.home, home);
        assert!(subcategory.deleted);
    }

    #[test]
    fn subcategory_builder_exported_from_entities() {
        let mut _builder: SubcategoryBuilder = SubcategoryBuilder::create_empty();
        let _entity: Subcategory = _builder
            .name("Export".to_string())
            .descriptions("".to_string())
            .parent(Uuid::nil())
            .home(Uuid::nil())
            .created_by(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(_entity.name, "Export");
    }
}
