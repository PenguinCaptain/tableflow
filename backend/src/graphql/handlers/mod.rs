pub mod app_handlers;
pub mod user_handlers;

use async_graphql::extensions::Tracing;
use async_graphql::{EmptySubscription, MergedObject, Schema};
use std::sync::Arc;

use crate::app_handlers::{AppMutation, AppQuery};
use crate::user_handlers::{UserMutation, UserQuery};
use crate::AppState;
use crate::services::ServiceRegistry;


#[derive(MergedObject, Default)]
pub struct RootQuery(UserQuery, AppQuery);

#[derive(MergedObject, Default)]
pub struct RootMutation(UserMutation, AppMutation);

// Create the schema
pub type RootSchema = Schema<RootQuery, RootMutation, EmptySubscription>;

pub fn create_schema(services: ServiceRegistry, state: Arc<AppState>) -> RootSchema {
    Schema::build(RootQuery::default(), RootMutation::default(), EmptySubscription)
        .data(state)
        .data(services.user)
        .data(services.auth)
        .data(services.restaurant)
        .data(services.reservation)
        .data(services.availability)
        .extension(Tracing)
        .finish()
} 