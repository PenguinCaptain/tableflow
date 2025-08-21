//! Business logic services

pub mod auth;
pub mod models;
pub mod restaurant;
pub mod user;
pub mod reservation;
pub mod availability;

pub use auth::AuthService;
pub use models::*;
pub use restaurant::RestaurantService;
pub use user::UserService;
pub use reservation::ReservationService; 
pub use availability::AvailabilityService;

use std::sync::Arc;

/// Aggregates all services to avoid passing multiple Arcs around
#[derive(Clone)]
pub struct ServiceRegistry {
    pub restaurant: Arc<RestaurantService>,
    pub reservation: Arc<ReservationService>,
    pub availability: Arc<AvailabilityService>,
    pub user: Arc<UserService>,
    pub auth: Arc<AuthService>,
}

impl ServiceRegistry {
    pub fn new(
        restaurant: Arc<RestaurantService>,
        reservation: Arc<ReservationService>,
        availability: Arc<AvailabilityService>,
        user: Arc<UserService>,
        auth: Arc<AuthService>,
    ) -> Self {
        Self { restaurant, reservation, availability, user, auth }
    }
}