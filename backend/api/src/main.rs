
use axum::{
    extract::State,
    http::StatusCode,
    routing::get,
    Router,
};

use sqlx::{postgres::PgPoolOptions, PgPool};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("Database connected successfully!");

    let app = Router::new()
        .route("/health", get(health))
        .route("/health/db", get(database_health))
        .with_state(pool);

    let listener = TcpListener::bind("127.0.0.1:3000").await?;

    println!("Server running on http://localhost:3000");

    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> &'static str {
    "OK"
}

async fn database_health(
    State(pool): State<PgPool>,
) -> (StatusCode, &'static str) {
    match sqlx::query("SELECT 1").execute(&pool).await {
        Ok(_) => (StatusCode::OK, "Database connected"),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            "Database unavailable",
        ),
    }
}
