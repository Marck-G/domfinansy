use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

pub type Geolocation = (f32, f32);

/// Entidad que representa una tienda o establecimiento comercial.
///
/// Este struct cuenta con un builder derivado [`ShopBuilder`] generado por
/// [`derive_builder`], con los atributos
/// `#[builder(setter(into, strip_option), default)]`.
///
/// - Los setters aceptan cualquier tipo que se convierta con `.into()`.
/// - Los campos `Option` se desenvuelven automáticamente (`strip_option`).
/// - Todos los campos tienen un valor por defecto (`default`), por lo que no
///   son estrictamente obligatorios en el builder.
///
/// ## Campos principales (recomendado establecer explícitamente)
/// - `id: Uuid` — identificador único de la tienda.
/// - `name: String` — nombre de la tienda.
/// - `is_online: bool` — indica si la tienda es en línea.
/// - `created_by: Uuid` — identificador del usuario que creó la tienda.
///
/// ## Campos opcionales (con valor por defecto)
/// - `location: Option<String>` — ubicación física, por defecto `None`.
/// - `geolocation: Option<Geolocation>` — coordenadas (latitud, longitud),
///   por defecto `None`.
/// - `created_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `updated_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `deleted: bool` — `false`.
///
/// `build()` devuelve `Result<Shop, BuilderError>`.
///
/// # Example
///
/// ```
/// use domain::entities::{Shop, ShopBuilder};
/// use uuid::Uuid;
///
/// let shop = ShopBuilder::default()
///     .id(Uuid::new_v4())
///     .name("Supermercado Central")
///     .is_online(false)
///     .created_by(Uuid::new_v4())
///     .build()
///     .expect("Shop debería construirse correctamente");
///
/// assert_eq!(shop.name, "Supermercado Central");
/// ```
#[derive(Debug, Deserialize, Serialize, Clone, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct Shop {
    pub id: Uuid,
    pub name: String,
    pub location: Option<String>,
    pub is_online: bool,
    pub geolocation: Option<Geolocation>,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub updated_at: NaiveDateTime,
    pub created_by: Uuid,
    pub deleted: bool,
}

impl Default for Shop {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name: String::new(),
            location: None,
            is_online: false,
            geolocation: None,
            created_at: chrono::Utc::now().naive_utc(),
            updated_at: chrono::Utc::now().naive_utc(),
            created_by: Uuid::nil(),
            deleted: false,
        }
    }
}

impl PartialEq for Shop {
    fn eq(&self, other: &Self) -> bool {
        self.name.to_lowercase() == other.name.to_lowercase()
            && self.is_online == other.is_online
            && self.deleted == other.deleted
    }
}

impl Entity for Shop {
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

impl Display for Shop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let coord = self.geolocation.unwrap_or((0.0, 0.0));
        write!(
            f,
            "Shop {} ({}) in {} (lat: {} long: {}) created by {}  {}",
            self.name,
            if self.is_online { "Online" } else { "Phisic" },
            self.location.clone().unwrap_or("".to_string()),
            coord.0,
            coord.1,
            self.created_by,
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
    fn shop_builder_all_fields_set() {
        let id = Uuid::now_v7();
        let created_by = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let geo: Geolocation = (40.4168, -3.7038);
        let shop = ShopBuilder::create_empty()
            .id(id)
            .name("Tienda Centro".to_string())
            .location("Calle Mayor 1".to_string())
            .is_online(false)
            .geolocation(geo)
            .created_at(now)
            .updated_at(now)
            .created_by(created_by)
            .deleted(false)
            .build()
            .unwrap();
        assert_eq!(shop.id, id);
        assert_eq!(shop.name, "Tienda Centro");
        assert_eq!(shop.location, Some("Calle Mayor 1".to_string()));
        assert!(!shop.is_online);
        assert_eq!(shop.geolocation, Some(geo));
        assert_eq!(shop.created_at, now);
        assert_eq!(shop.updated_at, now);
        assert_eq!(shop.created_by, created_by);
        assert!(!shop.deleted);
    }

    #[test]
    fn shop_builder_optional_fields_use_defaults() {
        let shop = ShopBuilder::create_empty()
            .name("Tienda minima".to_string())
            .created_by(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(shop.id, Uuid::nil());
        assert_eq!(shop.name, "Tienda minima");
        assert_eq!(shop.location, None);
        assert!(!shop.is_online);
        assert_eq!(shop.geolocation, None);
        assert_eq!(shop.created_by, Uuid::nil());
        assert!(!shop.deleted);
    }

    #[test]
    fn shop_builder_build_returns_result() {
        let result = ShopBuilder::create_empty()
            .name("Resultado".to_string())
            .created_by(Uuid::nil())
            .build();
        assert!(result.is_ok());
        let shop = result.unwrap();
        assert_eq!(shop.name, "Resultado");
    }

    #[test]
    fn shop_builder_setter_chaining() {
        let id = Uuid::now_v7();
        let created_by = Uuid::now_v7();
        let shop = ShopBuilder::create_empty()
            .id(id)
            .name("Encadenado".to_string())
            .is_online(true)
            .created_by(created_by)
            .deleted(true)
            .build()
            .unwrap();
        assert_eq!(shop.id, id);
        assert_eq!(shop.name, "Encadenado");
        assert!(shop.is_online);
        assert_eq!(shop.created_by, created_by);
        assert!(shop.deleted);
    }

    #[test]
    fn shop_builder_exported_from_entities() {
        let mut _builder: ShopBuilder = ShopBuilder::create_empty();
        let _entity: Shop = _builder
            .name("Export".to_string())
            .created_by(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(_entity.name, "Export");
    }
}
