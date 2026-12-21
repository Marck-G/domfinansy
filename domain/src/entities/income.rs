use std::fmt::Display;

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

/// Entidad que representa un ingreso financiero.
///
/// Este struct cuenta con un builder derivado [`IncomeBuilder`] generado por
/// [`derive_builder`], con los atributos
/// `#[builder(setter(into, strip_option), default)]`.
///
/// - Los setters aceptan cualquier tipo que se convierta con `.into()`.
/// - Los campos `Option` se desenvuelven automáticamente (`strip_option`).
/// - Todos los campos tienen un valor por defecto (`default`), por lo que no
///   son estrictamente obligatorios en el builder.
///
/// ## Campos principales (recomendado establecer explícitamente)
/// - `id: Uuid` — identificador único del ingreso.
/// - `amount: f32` — monto del ingreso.
/// - `owner: Uuid` — identificador del propietario del ingreso.
/// - `periodical: bool` — indica si el ingreso es periódico.
/// - `created_by: Uuid` — identificador del usuario que creó el ingreso.
///
/// ## Campos opcionales (con valor por defecto)
/// - `description: Option<String>` — descripción, por defecto `None`.
/// - `income_date: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `period_ref: Option<Uuid>` — referencia periódica, por defecto `None`.
/// - `created_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `update_at: NaiveDateTime` — `chrono::Utc::now().naive_utc()`.
/// - `deleted: bool` — `false`.
///
/// `build()` devuelve `Result<Income, BuilderError>`.
///
/// # Example
///
/// ```
/// use domain::entities::{Income, IncomeBuilder};
/// use uuid::Uuid;
///
/// let income = IncomeBuilder::default()
///     .id(Uuid::new_v4())
///     .amount(1500.0)
///     .owner(Uuid::new_v4())
///     .periodical(false)
///     .created_by(Uuid::new_v4())
///     .build()
///     .expect("Income debería construirse correctamente");
///
/// assert_eq!(income.amount, 1500.0);
/// ```
#[derive(Clone, Serialize, Deserialize, Debug, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct Income {
    pub id: Uuid,
    pub description: Option<String>,
    pub amount: f32,
    pub owner: Uuid,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub income_date: NaiveDateTime,
    pub periodical: bool,
    pub period_ref: Option<Uuid>,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub created_at: NaiveDateTime,
    #[builder(default = "chrono::Utc::now().naive_utc()")]
    pub update_at: NaiveDateTime,
    pub created_by: Uuid,
    pub deleted: bool,
}

impl Default for Income {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            description: None,
            amount: 0.0,
            owner: Uuid::nil(),
            income_date: Utc::now().naive_utc(),
            periodical: false,
            period_ref: None,
            created_at: Utc::now().naive_utc(),
            update_at: Utc::now().naive_utc(),
            created_by: Uuid::nil(),
            deleted: false,
        }
    }
}

impl PartialEq for Income {
    fn eq(&self, other: &Self) -> bool {
        self.amount == other.amount
            && self.income_date == other.income_date
            && self.periodical == other.periodical
            && self.deleted == other.deleted
    }
}

impl Entity for Income {
    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.update_at)
    }

    fn deleted(&self) -> Option<&bool> {
        Some(&self.deleted)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.deleted)
    }
}

impl Display for Income {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Income {} at {} of {} ({}) {}",
            self.id,
            self.income_date,
            self.amount,
            if self.periodical {
                "PERIODICAL"
            } else {
                "NO PERIODICAL"
            },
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
    fn income_builder_all_fields_set() {
        let id = Uuid::now_v7();
        let owner = Uuid::now_v7();
        let created_by = Uuid::now_v7();
        let period_ref = Uuid::now_v7();
        let now = Utc::now().naive_utc();
        let income = IncomeBuilder::create_empty()
            .id(id)
            .description("Sueldo mensual".to_string())
            .amount(1500.50_f32)
            .owner(owner)
            .income_date(now)
            .periodical(true)
            .period_ref(period_ref)
            .created_at(now)
            .update_at(now)
            .created_by(created_by)
            .deleted(false)
            .build()
            .unwrap();
        assert_eq!(income.id, id);
        assert_eq!(income.description, Some("Sueldo mensual".to_string()));
        assert_eq!(income.amount, 1500.50);
        assert_eq!(income.owner, owner);
        assert_eq!(income.income_date, now);
        assert!(income.periodical);
        assert_eq!(income.period_ref, Some(period_ref));
        assert_eq!(income.created_at, now);
        assert_eq!(income.update_at, now);
        assert_eq!(income.created_by, created_by);
        assert!(!income.deleted);
    }

    #[test]
    fn income_builder_optional_fields_use_defaults() {
        let income = IncomeBuilder::create_empty()
            .amount(100.0_f32)
            .owner(Uuid::nil())
            .created_by(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(income.id, Uuid::nil());
        assert_eq!(income.description, None);
        assert_eq!(income.amount, 100.0);
        assert_eq!(income.owner, Uuid::nil());
        assert!(!income.periodical);
        assert_eq!(income.period_ref, None);
        assert_eq!(income.created_by, Uuid::nil());
        assert!(!income.deleted);
    }

    #[test]
    fn income_builder_build_returns_result() {
        let result = IncomeBuilder::create_empty()
            .amount(50.0_f32)
            .owner(Uuid::nil())
            .created_by(Uuid::nil())
            .build();
        assert!(result.is_ok());
        let income = result.unwrap();
        assert_eq!(income.amount, 50.0);
    }

    #[test]
    fn income_builder_setter_chaining() {
        let id = Uuid::now_v7();
        let owner = Uuid::now_v7();
        let income = IncomeBuilder::create_empty()
            .id(id)
            .description("Venta".to_string())
            .amount(250.0_f32)
            .owner(owner)
            .periodical(false)
            .created_by(Uuid::nil())
            .deleted(true)
            .build()
            .unwrap();
        assert_eq!(income.id, id);
        assert_eq!(income.amount, 250.0);
        assert_eq!(income.owner, owner);
        assert!(!income.periodical);
        assert!(income.deleted);
    }

    #[test]
    fn income_builder_exported_from_entities() {
        let mut _builder: IncomeBuilder = IncomeBuilder::create_empty();
        let _entity: Income = _builder
            .amount(10.0_f32)
            .owner(Uuid::nil())
            .created_by(Uuid::nil())
            .build()
            .unwrap();
        assert_eq!(_entity.amount, 10.0);
    }
}
