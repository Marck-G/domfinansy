use uuid::Uuid;

pub struct UserListForHomeRequest {
    pub home: Uuid,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

impl Default for UserListForHomeRequest {
    fn default() -> Self {
        UserListForHomeRequest {
            home: Uuid::nil(),
            page: Some(1),
            limit: Some(50),
        }
    }
}

pub struct AdminUserListRequest {
    pub admin_key: String,
    pub admin: Uuid,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

impl Default for AdminUserListRequest {
    fn default() -> Self {
        AdminUserListRequest {
            admin_key: String::new(),
            admin: Uuid::nil(),
            page: Some(1),
            limit: Some(50),
        }
    }
}
