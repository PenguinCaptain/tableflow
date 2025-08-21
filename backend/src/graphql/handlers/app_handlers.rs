use async_graphql::{Context, FieldResult, Object, ID};
use async_graphql::types::connection::{Connection, Edge, EmptyFields, query};
use std::sync::Arc;
use uuid::Uuid;
use crate::services::models::*;
use crate::services::{RestaurantService, AvailabilityService, ReservationService};
use crate::graphql::scalars::{ConnectionExtras, Date};
use tracing::info;

// GraphQL Schema Root
#[derive(Default)]
pub struct AppQuery;

#[Object(cache_control(max_age = 0))]
impl AppQuery {
    // Restaurant queries
    async fn search_restaurants(
        &self,
        ctx: &Context<'_>,
        filter: Option<RestaurantFilterInput>,
        keyword: Option<String>,
        after: Option<String>,
        before: Option<String>,
        first: Option<i32>,
        last: Option<i32>,
    ) -> FieldResult<Connection<String, Restaurant, ConnectionExtras, EmptyFields>> {
        let restaurant_service = ctx.data::<Arc<RestaurantService>>()?;
        
        info!("Searching for restaurants with filter: {:?}, keyword: {:?}, after: {:?}, before: {:?}, first: {:?}, last: {:?}", filter, keyword, after, before, first, last);
        query(after, before, first, last, |after, _before, first, _last| async move {
            let (restaurants, cursors, total_count) = restaurant_service.search_restaurants(
                filter.clone(),
                keyword.clone(),
                after.clone(),
                first.map(|f| f as i64),
            )?;
            let total_count = total_count as i32;
            
            // Create connection with proper has_next_page logic
            let has_next_page = restaurants.len() >= first.unwrap_or(20) as usize;
            let mut connection = Connection::with_additional_fields(
                after.is_some(),
                has_next_page,
                ConnectionExtras { total_count },
            );
            
            // Add edges with cursors generated from repository
            connection.edges.extend(
                restaurants.into_iter().zip(cursors.iter()).enumerate().map(|(_index, (restaurant, cursor))| {
                    Edge::with_additional_fields(
                        cursor.clone(),
                        restaurant,
                        EmptyFields
                    )
                })
            );
            
            Ok::<_, async_graphql::Error>(connection)
        }).await
    }

    async fn search_suggestions(
        &self,
        ctx: &Context<'_>,
        keyword: Option<String>,
        filter: Option<RestaurantFilterInput>,
    ) -> FieldResult<Vec<SearchSuggestion>> {
        let restaurant_service = ctx.data::<Arc<RestaurantService>>()?;
        let keyword = keyword.unwrap_or_default();
        let suggestions = restaurant_service
            .search_suggestions(&keyword, filter)
            .map_err(|e| async_graphql::Error::new(format!("Failed to fetch search suggestions: {}", e)))?;
        Ok(suggestions)
    }

    async fn restaurant(&self, ctx: &Context<'_>, id: ID) -> FieldResult<Restaurant> {
        let restaurant_service = ctx.data::<Arc<RestaurantService>>()?;
        let restaurant_id = Uuid::try_from(id).map_err(|_| {
            crate::error::AppError::Validation("Invalid restaurant ID".to_string())
        })?;
        
        let restaurant = restaurant_service.get_restaurant(restaurant_id)?
            .ok_or_else(|| async_graphql::Error::new("Restaurant not found"))?;
        
        Ok(restaurant.into())
    }

    async fn availabilities(
        &self,
        ctx: &Context<'_>,
        restaurant_id: ID,
        from: Option<Date>,
        after: Option<String>,
        before: Option<String>,
        first: Option<i32>,
        last: Option<i32>,
    ) -> FieldResult<Connection<String, Availability, ConnectionExtras, EmptyFields>> {
        let availability_service = ctx.data::<Arc<AvailabilityService>>()?;
        let restaurant_uuid = Uuid::try_from(restaurant_id).map_err(|_| {
            crate::error::AppError::Validation("Invalid restaurant ID".to_string())
        })?;
        
        query(after, before, first, last, |after, _before, first, _last| async move {
            let from_date = from.map(|d| d.into()).unwrap_or_else(|| chrono::Utc::now().date_naive());
            
            // Decode cursor if provided
            // let after_cursor = if let Some(cursor_str) = &after {
            //     let decoded_bytes = general_purpose::STANDARD.decode(cursor_str)
            //         .map_err(|_| async_graphql::Error::new("Invalid cursor format"))?;
            //     let cursor_json = String::from_utf8(decoded_bytes)
            //         .map_err(|_| async_graphql::Error::new("Invalid cursor encoding"))?;
            //     Some(cursor_json)
            // } else {
            //     None
            // };
            
            let (availabilities, total_count) = availability_service.get_availability(
                restaurant_uuid,
                from_date,
                after.clone(),
                first.map(|f| f as i32),
            ).map_err(|e| async_graphql::Error::new(format!("Failed to fetch availabilities: {}", e)))?;
            let total_count = total_count as i32;

            let has_next_page = availabilities.len() >= first.unwrap_or(7) as usize;
            let mut connection = Connection::with_additional_fields(
                after.is_some(),
                has_next_page,
                ConnectionExtras { total_count },
            );

            // Generate cursors directly from nodes using natural unique constraint
            connection.edges.extend(
                availabilities.into_iter().enumerate().map(|(index, availability)| {
                    // Create cursor from availability data using (restaurant_id, date)
                    let date: chrono::NaiveDate = availability.date.clone().into();
                    let cursor = crate::repositories::pagination::AvailabilityCursor {
                        restaurant_id: restaurant_uuid,
                        date: date,
                    };
                    let cursor_string = cursor.encode()
                        .unwrap_or_else(|_| format!("fallback_{}", index));
                    
                    Edge::with_additional_fields(
                        cursor_string,
                        availability,
                        EmptyFields
                    )
                })
            );

            Ok::<_, async_graphql::Error>(connection)
        }).await
    }

    // User operations moved to `UserQuery` in graphql::user_handlers



    // Reservation queries
    async fn reservation(&self, ctx: &Context<'_>, id: ID) -> FieldResult<Option<Reservation>> {
        let reservation_service = ctx.data::<Arc<ReservationService>>()?;
        let id_str = id.to_string();
        let reservation_id: i32 = id_str.parse().map_err(|_| {
            async_graphql::Error::new("Invalid reservation ID")
        })?;
        let reservation = reservation_service.get_reservation(reservation_id)?;
        Ok(reservation)
    }

    async fn user_reservations(&self, ctx: &Context<'_>, user_id: ID) -> FieldResult<Vec<Reservation>> {
        let reservation_service = ctx.data::<Arc<ReservationService>>()?;
        let user_uuid = Uuid::try_from(user_id).map_err(|_| {
            async_graphql::Error::new("Invalid user ID")
        })?;
        let reservations = reservation_service.get_user_reservations(user_uuid)?;
        Ok(reservations)
    }

    async fn restaurant_reservations(&self, ctx: &Context<'_>, restaurant_id: ID) -> FieldResult<Vec<Reservation>> {
        let reservation_service = ctx.data::<Arc<ReservationService>>()?;
        let restaurant_uuid = Uuid::try_from(restaurant_id).map_err(|_| {
            async_graphql::Error::new("Invalid restaurant ID")
        })?;
        let reservations = reservation_service.get_restaurant_reservations(restaurant_uuid)?;
        Ok(reservations)
    }
}

// Mutation Root
#[derive(Default)]
pub struct AppMutation;

#[Object(cache_control(no_cache))]
impl AppMutation {
    async fn placeholder(&self, _ctx: &Context<'_>) -> FieldResult<String> {
        Ok("placeholder".to_string())
    }
}