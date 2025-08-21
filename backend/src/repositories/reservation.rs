use crate::{
    db::Database,
    error::Result,
    repositories::{
        availability::TimeSlotDTO,
        models::{ReservationStatus, *},
        restaurant::{RestaurantDTO, RestaurantRepository},
    },
    services::models::{Reservation, Restaurant, TimeSlot, User},
};
use diesel::prelude::*;
use uuid::Uuid;

/// Repository for reservation data access with complex joins
pub struct ReservationRepository {
    db: Database,
    restaurant_repository: RestaurantRepository,
}

impl ReservationRepository {
    pub fn new(db: Database, restaurant_repository: RestaurantRepository) -> Self {
        Self {
            db,
            restaurant_repository,
        }
    }

    /// Get reservation with full context (user, restaurant, time slot)
    pub fn get_reservation(&self, reservation_id: i32) -> Result<Option<ReservationDTO>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::{reservations, restaurants, time_slots, users};

        // Join all tables to get complete reservation context
        let result = reservations::table
            .inner_join(users::table)
            .inner_join(restaurants::table)
            .inner_join(time_slots::table)
            .filter(reservations::id.eq(reservation_id))
            .select((
                reservations::all_columns,
                users::all_columns,
                restaurants::all_columns,
                time_slots::all_columns,
            ))
            .first::<(DbReservation, DbUser, DbRestaurant, DbTimeSlot)>(&mut conn)
            .optional()?;

        match result {
            Some((reservation, user, restaurant, time_slot)) => {
                let time_slot = TimeSlotDTO::with_tz(time_slot, &restaurant.timezone);
                let restaurant = self
                    .restaurant_repository
                    .get_restaurant(restaurant.id)?
                    .ok_or_else(|| {
                        crate::error::AppError::NotFound("Restaurant not found".to_string())
                    })?;
                Ok(Some(ReservationDTO {
                    reservation,
                    user,
                    restaurant,
                    time_slot,
                }))
            }
            None => Ok(None),
        }
    }

    /// Get user's reservations with restaurant details
    pub fn get_user_reservations(&self, user_id: Uuid) -> Result<Vec<ReservationDTO>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::{reservations, restaurants, time_slots, users};

        let results = reservations::table
            .inner_join(restaurants::table)
            .inner_join(time_slots::table)
            .inner_join(users::table)
            .filter(reservations::user_id.eq(user_id))
            .order(reservations::created_at.desc())
            .select((
                reservations::all_columns,
                users::all_columns,
                restaurants::all_columns,
                time_slots::all_columns,
            ))
            .load::<(DbReservation, DbUser, DbRestaurant, DbTimeSlot)>(&mut conn)?;

        Ok(results
            .into_iter()
            .filter_map(|(reservation, user, restaurant, time_slot)| {
                let time_slot = TimeSlotDTO::with_tz(time_slot, &restaurant.timezone);
                let restaurant = self.restaurant_repository.get_restaurant(restaurant.id);
                match restaurant {
                    Ok(Some(restaurant)) => Some(ReservationDTO {
                        reservation,
                        user,
                        restaurant,
                        time_slot,
                    }),
                    Ok(None) => None,
                    Err(_) => None,
                }
            })
            .collect())
    }

    /// Get restaurant's reservations with user details
    pub fn get_restaurant_reservations(
        &self,
        restaurant_id_param: Uuid,
    ) -> Result<Vec<ReservationDTO>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::{reservations, restaurants, time_slots, users};

        let results = reservations::table
            .inner_join(restaurants::table)
            .inner_join(time_slots::table)
            .inner_join(users::table)
            .filter(reservations::restaurant_id.eq(restaurant_id_param))
            .order(reservations::created_at.desc())
            .select((
                reservations::all_columns,
                users::all_columns,
                restaurants::all_columns,
                time_slots::all_columns,
            ))
            .load::<(DbReservation, DbUser, DbRestaurant, DbTimeSlot)>(&mut conn)?;

        Ok(results
            .into_iter()
            .filter_map(|(reservation, user, restaurant, time_slot)| {
                let time_slot = TimeSlotDTO::with_tz(time_slot, &restaurant.timezone);
                let restaurant = self.restaurant_repository.get_restaurant(restaurant.id);
                match restaurant {
                    Ok(Some(restaurant)) => Some(ReservationDTO {
                        reservation,
                        user,
                        restaurant,
                        time_slot,
                    }),
                    Ok(None) => None,
                    Err(_) => None,
                }
            })
            .collect())
    }

    /// Create a new reservation
    pub fn create_reservation(&self, new_reservation: NewDbReservation) -> Result<DbReservation> {
        let mut conn = self.db.get_connection()?;

        diesel::insert_into(crate::schema::reservations::table)
            .values(&new_reservation)
            .get_result::<DbReservation>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))
    }

    /// Update reservation status
    pub fn update_reservation_status(
        &self,
        reservation_id: i32,
        new_status: ReservationStatus,
    ) -> Result<DbReservation> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::reservations::dsl::*;

        diesel::update(reservations.filter(id.eq(reservation_id)))
            .set((status.eq(new_status), updated_at.eq(chrono::Utc::now())))
            .get_result::<DbReservation>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))
    }
}

// Composite data structures for joined results
#[derive(Debug, Clone)]
pub struct ReservationDTO {
    pub reservation: DbReservation,
    pub user: DbUser,
    pub restaurant: RestaurantDTO,
    pub time_slot: TimeSlotDTO,
}

#[derive(Debug, Clone)]
pub struct ReservationWithRestaurant {
    pub reservation: Reservation,
    pub restaurant: Restaurant,
    pub time_slot: TimeSlot,
}

#[derive(Debug, Clone)]
pub struct ReservationWithUser {
    pub reservation: Reservation,
    pub user: User,
    pub time_slot: TimeSlot,
}
