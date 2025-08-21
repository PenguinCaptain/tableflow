use crate::{
    error::Result,
    repositories::{reservation::ReservationRepository},
    services::models::*,
};
use uuid::Uuid;

pub struct ReservationService {
    repository: ReservationRepository,
}

impl ReservationService {
    pub fn new(repository: ReservationRepository) -> Self {
        Self { repository }
    }

    pub fn get_reservation(&self, reservation_id: i32) -> Result<Option<Reservation>> {
        self.repository
            .get_reservation(reservation_id)
            .map(|opt| opt.map(|dto| dto.into()))
    }

    pub fn get_user_reservations(&self, user_id: Uuid) -> Result<Vec<Reservation>> {
        self.repository
            .get_user_reservations(user_id)
            .map(|list| list.into_iter().map(|dto| dto.into()).collect())
    }

    pub fn get_restaurant_reservations(&self, restaurant_id: Uuid) -> Result<Vec<Reservation>> {
        self.repository
            .get_restaurant_reservations(restaurant_id)
            .map(|list| list.into_iter().map(|dto| dto.into()).collect())
    }
} 