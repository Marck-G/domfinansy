mod database;
mod server;

#[cfg(feature = "dev")]
fn load_env() {
    dotenvy::dotenv().ok();
}

#[cfg(not(feature = "dev"))]
fn load_env() {
    dotenvy::dotenv().ok();
}

#[tokio::main]
async fn main() {
    load_env();
}
