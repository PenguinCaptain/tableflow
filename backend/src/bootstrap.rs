use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::{extract::State, http::HeaderMap};
use chrono::{Duration as ChronoDuration, Utc};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use tracing::error;
use std::sync::Arc;
use tokio_cron_scheduler::{Job, JobScheduler};

use crate::{
    graphql::{create_schema, RootSchema},
    repositories::{
        AvailabilityRepository, ReservationRepository, RestaurantRepository, UserRepository,
    },
    services::{
        AuthService, AvailabilityService, ReservationService, RestaurantService, ServiceRegistry, UserService,
    },
    AppState, Database,
};

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub fn build_schema(state: Arc<AppState>) -> RootSchema {
    // Create repositories
    let restaurant_repo = RestaurantRepository::new(state.db.clone());
    let availability_repo = AvailabilityRepository::new(state.db.clone());
    let user_repo = Arc::new(UserRepository::new(state.db.clone()));
    let reservation_repo = ReservationRepository::new(
        state.db.clone(),
        RestaurantRepository::new(state.db.clone()),
    );

    // Create services and aggregate into a registry
    let restaurant_service = Arc::new(RestaurantService::new(restaurant_repo));
    let availability_service = Arc::new(AvailabilityService::new(
        availability_repo,
        RestaurantRepository::new(state.db.clone()),
    ));
    let user_service = Arc::new(UserService::new(user_repo.clone()));
    let reservation_service = Arc::new(ReservationService::new(reservation_repo));
    let auth_service = Arc::new(AuthService::new(user_repo, user_service.clone()));

    let registry = ServiceRegistry::new(
        restaurant_service,
        reservation_service,
        availability_service,
        user_service,
        auth_service,
    );

    let public_schema = create_schema(registry, state);
    public_schema
}

pub async fn graphql_handler(
    State(schema): State<RootSchema>,
    headers: HeaderMap,
    req: GraphQLRequest,
) -> GraphQLResponse {
    let mut req = req.into_inner();
    req = req.data(headers);
    schema.execute(req).await.into()
}

pub fn run_migrations(db: &Database) {
    match db.get_connection() {
        Ok(mut conn) => {
            if let Err(e) = conn.run_pending_migrations(MIGRATIONS) {
                error!(error = %e, "Failed to run migrations");
            }
        }
        Err(e) => {
            error!(error = %e, "Failed to get connection from pool for migrations");
        }
    }
}

pub async fn run_generation(state: Arc<AppState>) {
    let availability_repo = AvailabilityRepository::new(state.db.clone());
    let availability_service = AvailabilityService::new(
        availability_repo,
        RestaurantRepository::new(state.db.clone()),
    );
    let today = Utc::now().date_naive();
    let end_date = today + ChronoDuration::days(60);
    if let Ok(restaurant_ids) = availability_service.restaurant_repo.list_restaurant_ids() {
        let _ = availability_service.generate_for_window(
            &restaurant_ids,
            today,
            end_date,
            chrono::NaiveTime::from_hms_opt(10, 0, 0).unwrap(),
            chrono::NaiveTime::from_hms_opt(22, 0, 0).unwrap(),
            15,
            10,
        ).map_err(|e| {
            error!("Error generating availabilities: {:?}", e);
            e
        });
        let _ = availability_service.purge_before(today).map_err(|e| {
            error!("Error purging availabilities: {:?}", e);
            e
        });
    }
}

pub async fn schedule_generation_job(scheduler: &mut JobScheduler, state: Arc<AppState>) -> anyhow::Result<()> {
    let state_clone = state.clone();
    // Daily at 00:00:05 UTC
    let job = Job::new_async("5 0 0 * * *", move |_uuid, _l| {
        let state = state_clone.clone();
        Box::pin(async move {
            run_generation(state).await;
        })
    })?;
    scheduler.add(job).await?;
    Ok(())
}
