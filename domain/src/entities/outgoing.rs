use std::fmt::Display;

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

/// Entidad que representa un egreso o gasto financiero.
///
/// Este struct cuenta con un builder derivado [`OutgoingBuilder`] generado por
/// [`derive_builder`], con los atributos
/// `#[builder(setter(into, strip_option), default)]`.
///
/// - Los setters aceptan cualquier tipo que se convierta con `.into()`.
/// - Los campos `Option` se desenvuelven automáticamente (`strip_option`).
/// - Todos los campos tienen un valor por defecto (`default`), por lo que no
///   son estrictamente obligatorios en el builder.
///
/// ## Campos principales (recomendado establecer explícitamente)
/// - `id: Uuid` — identificador único del egreso.
/// - `amount: f32` — monto del egreso.
/// - `buyer: Uuid` — identificador del comprador.
/// - `category: Uuid` — identificador de la categoría.
/// - `created_by: Uuid` — identificador del usuario que registró el egreso.
/// - `home: Uuid` — identificador del hogar al que pertenece.
///
/// ## Campos opcionales (con valor por defecto)
/// - `description: Option<String>` — descripción, por defecto `None`.
/// - `buy_date: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `location: Option<Uuid>` — ubicación, por defecto `None`.
/// - `subcategory: Option<Uuid>` — subcategoría, por defecto `None`.
/// - `created_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `updated_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `deleted: bool` — `false`.
/// - `image: Option<String>` — ruta o URL de imagen, por defecto `None`.
///
/// `build()` devuelve `Result<Outgoing, BuilderError>`.
///
/// # Example
///
/// ```
/// use domain::entities::{Outgoing, OutgoingBuilder};
/// use uuid::Uuid;
///
/// let outgoing = OutgoingBuilder::default()
///     .id(Uuid::new_v4())
///     .amount(45.50)
///     .buyer(Uuid::new_v4())
///     .category(Uuid::new_v4())
///     .created_by(Uuid::new_v4())
///     .home(Uuid::new_v4())
///     .build()
///     .expect("Outgoing debería construirse correctamente");
///
/// assert_eq!(outgoing.amount, 45.50);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct Outgoing {
    pub id: Uuid,
    pub description: Option<String>,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub buy_date: NaiveDateTime,
    pub amount: f32,
    pub location: Option<Uuid>,
    pub buyer: Uuid,
    pub category: Uuid,
    pub subcategory: Option<Uuid>,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    pub created_by: Uuid,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub updated_at: NaiveDateTime,
    pub home: Uuid,
    pub deleted: bool,
    pub image: Option<String>,
}

impl Default for Outgoing {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            description: None,
            buy_date: Utc::now().naive_utc(),
            amount: 0.0,
            location: None,
            buyer: Uuid::nil(),
            category: Uuid::nil(),
            subcategory: None,
            created_at: Utc::now().naive_utc(),
            created_by: Uuid::nil(),
            updated_at: Utc::now().naive_utc(),
            home: Uuid::nil(),
            deleted: false,
            image: None,
        }
    }
}

impl PartialEq for Outgoing {
    fn eq(&self, other: &Self) -> bool {
        self.buy_date == other.buy_date
            && self.amount == other.amount
            && self.location == other.location
            && self.home == other.home
            && self.deleted == other.deleted
    }
}

impl Entity for Outgoing {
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

impl Display for Outgoing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Outgoing {} @ {} of {} EUR. for home: {} ({})",
            self.id,
            self.buy_date,
            self.amount,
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
    fn outgoing_builder_all_fields_set() {
        let id = Uuid::now_v7();
        let buyer = Uuid::now_v7();
        let category = Uuid::now_v7();
        let created_by = Uuid::now_v7();
        let home_id = Uuid::now_v7();
        let location = Uuid::now_v7();
        let subcategory = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let outgoing = OutgoingBuilder::create_empty()
            .id(id)
            .description("Compra de comida".to_string())
            .buy_date(now)
            .amount(45.75_f32)
            .location(location)
            .buyer(buyer)
            .category(category)
            .subcategory(subcategory)
            .created_at(now)
            .created_by(created_by)
            .updated_at(now)
            .home(home_id)
            .deleted(false)
            .image("img.jpg".to_string())
            .build()
            .unwrap();
        assert_eq!(outgoing.id, id);
        assert_eq!(outgoing.description, Some("Compra de comida".to_string()));
        assert_eq!(outgoing.buy_date, now);
        assert_eq!(outgoing.amount, 45.75);
        assert_eq!(outgoing.location, Some(location));
        assert_eq!(outgoing.buyer, buyer);
        assert_eq!(outgoing.category, category);
        assert_eq!(outgoing.subcategory, Some(subcategory));
        assert_eq!(outgoing.created_at, now);
        assert_eq!(outgoing.created_by, created_by);
        assert_eq!(outgoing.updated_at, now);
        assert_eq!(outgoing.home, home_id);
        assert!(!outgoing.deleted);
        assert_eq!(outgoing.image, Some("img.jpg".to_string()));
    }

    #[test]
    fn outgoing_builder_optional_fields_use_defaults() {
        let outgoing = OutgoingBuilder::create_empty()
            .amount(10.0_f32)
            .buyer(Uuid::nil())
            .category(Uuid::nil())
            .created_by(Uuid::nil())
            .home(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(outgoing.id, Uuid::nil());
        assert_eq!(outgoing.description, None);
        assert_eq!(outgoing.amount, 10.0);
        assert_eq!(outgoing.buyer, Uuid::nil());
        assert_eq!(outgoing.category, Uuid::nil());
        assert_eq!(outgoing.subcategory, None);
        assert_eq!(outgoing.created_by, Uuid::nil());
        assert_eq!(outgoing.home, Uuid::nil());
        assert_eq!(outgoing.image, None);
        assert!(!outgoing.deleted);
    }

    #[test]
    fn outgoing_builder_build_returns_result() {
        let result = OutgoingBuilder::create_empty()
            .amount(20.0_f32)
            .buyer(Uuid::nil())
            .category(Uuid::nil())
            .created_by(Uuid::nil())
            .home(Uuid::nil())
            .build();
        assert!(result.is_ok());
        let outgoing = result.unwrap();
        assert_eq!(outgoing.amount, 20.0);
    }

    #[test]
    fn outgoing_builder_setter_chaining() {
        let id = Uuid::now_v7();
        let buyer = Uuid::now_v7();
        let category = Uuid::now_v7();
        let outgoing = OutgoingBuilder::create_empty()
            .id(id)
            .description("Gasolina".to_string())
            .amount(60.0_f32)
            .buyer(buyer)
            .category(category)
            .created_by(Uuid::nil())
            .home(Uuid::nil())
            .deleted(true)
            .build()
            .unwrap();
        assert_eq!(outgoing.id, id);
        assert_eq!(outgoing.amount, 60.0);
        assert_eq!(outgoing.buyer, buyer);
        assert_eq!(outgoing.category, category);
        assert!(outgoing.deleted);
    }

    #[test]
    fn outgoing_builder_exported_from_entities() {
        let mut _builder: OutgoingBuilder = OutgoingBuilder::create_empty();
        let _entity: Outgoing = _builder
            .amount(5.0_f32)
            .buyer(Uuid::nil())
            .category(Uuid::nil())
            .created_by(Uuid::nil())
            .home(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(_entity.amount, 5.0);
    }
}
