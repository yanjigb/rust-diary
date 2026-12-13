mod checker;
mod error;
mod routes;
mod state;
mod telemetry;

use axum::Router;
use axum::http::{HeaderName, Method, header::CONTENT_TYPE};
use axum::middleware;
use axum::routing::{delete, get};
use sqlx::postgres::PgPoolOptions;

use crate::state::AppState;

use tower_http::cors::{Any, CorsLayer};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let metrics_handle = telemetry::install_recorder();

    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    sqlx::migrate!().run(&pool).await?;

    let state = AppState {
        pool,
        http: checker::http_client(),
    };

    checker::spawn(state.clone());

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            CONTENT_TYPE,
            HeaderName::from_static("x-client"),
        ]);

    let app = Router::new()
        .route(
            "/monitors",
            get(routes::list_monitors).post(routes::create_monitor),
        )
        .route("/monitors/{id}", delete(routes::delete_monitor))
        .route(
            "/metrics",
            get(move || std::future::ready(metrics_handle.render())),
        )
        .route_layer(middleware::from_fn(telemetry::track_http))
        .layer(cors)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Pulse backend is running on http://localhost:3000");

    tracing::info!("Server started");
    axum::serve(listener, app).await?;

    Ok(())
}
