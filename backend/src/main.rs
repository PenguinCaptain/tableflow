use async_graphql::http::GraphiQLSource;
use axum::{
    http::Method,
    response::{self, IntoResponse},
    routing::get,
    Router,
};
use diesel::PgConnection;
use std::sync::Arc;
use tableflow::bootstrap::{build_schema, graphql_handler};
use tableflow::config::EnvVars;
use tokio_cron_scheduler::JobScheduler;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tracing::info;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_error::ErrorLayer;
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use tableflow::{config::Config, db::Database, AppState};

async fn graphiql_public() -> impl IntoResponse {
    get_graphiql("/graphql").await
}

async fn get_graphiql(endpoint: &str) -> impl IntoResponse {
    response::Html(GraphiQLSource::build().endpoint(endpoint).finish())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables
    let env_vars = EnvVars::from_env()?;

    // Load configuration
    let config = Config::read()?;

    let env_filter = EnvFilter::new(config.log_level.clone());

    //let file_appender = tracing_appender::rolling::hourly("logs", "tableflow.log");
    let file_appender = RollingFileAppender::builder()
        .rotation(Rotation::HOURLY)
        .filename_prefix("tableflow")
        .filename_suffix("log")
        .build("logs")?;

    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    let stdout_layer = fmt::layer()
        .pretty()
        .with_writer(std::io::stdout);

    let file_layer = fmt::layer().json()
        .with_target(false)
        .with_line_number(true)
        .with_span_events(fmt::format::FmtSpan::ENTER)
        .with_writer(non_blocking);

    tracing_subscriber::registry()
        .with(env_filter)
        .with(ErrorLayer::default())
        .with(stdout_layer)
        .with(file_layer)
        .init();

    info!("Starting TableFlow GraphQL server...");

    // Database connection
    let manager =
        diesel::r2d2::ConnectionManager::<PgConnection>::new(env_vars.database_url.clone());
    let pool = diesel::r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool");

    // Create database and services
    let db = Database::new(Arc::new(pool));

    // Run migrations
    tableflow::bootstrap::run_migrations(&db);

    let state = AppState {
        db: db.clone(),
        config: config.clone(),
        env_vars: env_vars.clone(),
    };
    let state = Arc::new(state);

    let schema = build_schema(state.clone());

    // Bootstrap generation now and schedule a daily cron at 00:00:05 UTC
    tableflow::bootstrap::run_generation(state.clone()).await;

    let mut job_scheduler = JobScheduler::new().await?;
    job_scheduler.init().await?;

    tableflow::bootstrap::schedule_generation_job(&mut job_scheduler, state.clone()).await?;

    job_scheduler.start().await?;

    // CORS configuration
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any);

    // let internal_secret = env_vars.internal_auth_secret.clone();
    // let internal_layer = ValidateRequestHeaderLayer::custom(move |req: &mut http::Request<_>| {
    //     if !config.internal_auth_enabled {
    //         return Ok(());
    //     }

    //     if let Some(value) = req.headers().get("x-internal-auth") {
    //         if value == internal_secret.as_str() {
    //             return Ok(());
    //         }
    //     }
    //     let mut resp = http::Response::new(axum::body::Body::empty());
    //     *resp.status_mut() = http::StatusCode::UNAUTHORIZED;
    //     Err(resp)
    // });

    let app = Router::new()
        .route("/", get(health_check))
        .route("/graphql", get(graphiql_public).post(graphql_handler))
        .layer(ServiceBuilder::new().layer(cors))
        .with_state(schema);

    // Run it
    let listener = tokio::net::TcpListener::bind(&config.server_addr()).await?;
    info!(
        "GraphQL server listening on http://{}",
        config.server_addr()
    );
    info!(
        "GraphiQL interface available at http://{}/graphql",
        config.server_addr()
    );

    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> &'static str {
    "TableFlow GraphQL Server is running!"
}
