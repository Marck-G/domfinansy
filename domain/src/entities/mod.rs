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
pub use category::Category;
use chrono::{NaiveDateTime, Utc};
#[allow(unused_imports)]
pub use home::{Home, HomeBuilder};
#[allow(unused_imports)]
pub use income::Income;
#[allow(unused_imports)]
pub use ownership::Ownership;
#[allow(unused_imports)]
pub use priority::Priority;
#[allow(unused_imports)]
pub use rol::Role;
#[allow(unused_imports)]
pub use shop::{Geolocation, Shop};
#[allow(unused_imports)]
pub use subcategory::Subcategory;
#[allow(unused_imports)]
pub use user::User;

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
