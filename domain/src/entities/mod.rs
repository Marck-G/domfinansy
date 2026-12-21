//! # Módulo `entities`
//!
//! Este módulo define todas las entidades de dominio del gestor financiero y
//! exporta sus respectivos builders generados con [`derive_builder`].
//!
//! Todos los builders utilizan los atributos
//! `#[builder(setter(into, strip_option), default)]`, lo que significa:
//!
//! - Los setters aceptan cualquier tipo que implemente `Into<T>` para el
//!   campo correspondiente.
//! - Los campos `Option<T>` se desenvuelven automáticamente (`strip_option`).
//! - Todos los campos tienen un valor por defecto (`default`), por lo que no
//!   son estrictamente obligatorios al construir.
//!
//! Cada entidad `X` tiene un builder `XBuilder` que se exporta desde este
//! módulo. El método `build()` devuelve `Result<X, BuilderError>`.
//!
//! # Example
//!
//! ```
//! use domain::entities::{Home, HomeBuilder};
//! use uuid::Uuid;
//!
//! let home = HomeBuilder::default()
//!     .id(Uuid::new_v4())
//!     .name("Mi Hogar")
//!     .build()
//!     .expect("Home debería construirse");
//! ```
//!
//! Entidades disponibles:
//! - [`Home`] / [`HomeBuilder`]
//! - [`User`] / [`UserBuilder`]
//! - [`Category`] / [`CategoryBuilder`]
//! - [`Income`] / [`IncomeBuilder`]
//! - [`Outgoing`] / [`OutgoingBuilder`]
//! - [`Ownership`] / [`OwnershipBuilder`]
//! - [`Priority`] / [`PriorityBuilder`]
//! - [`Role`] / [`RoleBuilder`]
//! - [`Shop`] / [`ShopBuilder`]
//! - [`Subcategory`] / [`SubcategoryBuilder`]

pub mod category;
pub mod home;
pub mod income;
pub mod outgoing;
pub mod ownership;
pub mod priority;
pub mod rol;
pub mod shop;
pub mod subcategory;
pub mod user;

#[allow(unused_imports)]
pub use category::{Category, CategoryBuilder};
use chrono::{NaiveDateTime, Utc};
#[allow(unused_imports)]
pub use home::{Home, HomeBuilder};
#[allow(unused_imports)]
pub use income::{Income, IncomeBuilder};
#[allow(unused_imports)]
pub use outgoing::{Outgoing, OutgoingBuilder};
#[allow(unused_imports)]
pub use ownership::{Ownership, OwnershipBuilder};
#[allow(unused_imports)]
pub use priority::{Priority, PriorityBuilder};
#[allow(unused_imports)]
pub use rol::{Role, RoleBuilder};
#[allow(unused_imports)]
pub use shop::{Geolocation, Shop, ShopBuilder};
#[allow(unused_imports)]
pub use subcategory::{Subcategory, SubcategoryBuilder};
#[allow(unused_imports)]
pub use user::{User, UserBuilder};

#[allow(dead_code)]
pub trait Entity {
    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        None
    }
    fn touch(&mut self) {
        if let Some(t) = self.updated_at_mut() {
            *t = Utc::now().naive_utc();
        }
    }
    fn deleted_mut(&mut self) -> Option<&mut bool> {
        None
    }
    fn deleted(&self) -> Option<&bool> {
        None
    }
    fn is_deleted(&self) -> bool {
        let out = self.deleted().map_or(false, |d| *d);
        out.clone()
    }
    fn delete(&mut self) {
        if let Some(d) = self.deleted_mut() {
            *d = true
        }
    }
    fn is_available(&self) {}
}
