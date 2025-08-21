use chrono::{Duration as ChronoDuration, Utc};
use uuid::Uuid;

use crate::{
    error::Result,
    parse_tz_offset,
    repositories::{
        availability::AvailabilityRepository,
        models::{NewDbAvailability, NewDbTimeSlot},
        restaurant::RestaurantRepository,
        DbAvailability,
    },
    services::models::{Availability, TimeSlot},
};
use chrono::TimeZone;

/// Service responsible for availability and time slot operations
pub struct AvailabilityService {
    pub repository: AvailabilityRepository,
    pub restaurant_repo: RestaurantRepository,
}

impl AvailabilityService {
    pub fn new(repository: AvailabilityRepository, restaurant_repo: RestaurantRepository) -> Self {
        Self {
            repository,
            restaurant_repo,
        }
    }

    pub fn list_restaurant_ids(&self) -> Result<Vec<Uuid>> {
        self.restaurant_repo.list_restaurant_ids()
    }

    /// Get availability with cursor pagination
    pub fn get_availability(
        &self,
        restaurant_id: Uuid,
        from_date: chrono::NaiveDate,
        after_cursor: Option<String>,
        first: Option<i32>,
    ) -> Result<(Vec<Availability>, i64)> {
        // Get total count before fetching paginated list
        let total = self
            .repository
            .count_availabilities(restaurant_id, from_date)?;

        let availabilities = self.repository.get_availability(
            restaurant_id,
            from_date,
            after_cursor.as_deref(),
            first.unwrap_or(7) as i64,
        )?;
        Ok((
            availabilities.into_iter().map(|a| a.into()).collect(),
            total,
        ))
    }

    /// Get time slots with cursor pagination
    pub fn get_time_slots(
        &self,
        availability_id: i32,
        time_after: Option<chrono::NaiveTime>,
        min_available: i32,
        after_cursor: Option<String>,
        first: Option<i64>,
    ) -> Result<(Vec<TimeSlot>, i64)> {
        // Compose the cutoff UTC datetime from availability date and restaurant timezone
        let (date, tz) = self
            .repository
            .get_availability_date_and_timezone(availability_id)?;
        let offset = crate::services::models::parse_tz_offset(&tz)
            .unwrap_or_else(|| chrono::FixedOffset::east_opt(0).unwrap());
        let local_dt = offset
            .from_local_datetime(&date.and_time(
                time_after.unwrap_or_default()),
            )
            .single()
            .unwrap();
        let after_datetime_utc = local_dt.with_timezone(&Utc);

        // Get total count before fetching paginated list
        let total =
            self.repository
                .count_time_slots(availability_id, after_datetime_utc, min_available)?;

        let time_slots = self.repository.get_time_slots(
            availability_id,
            after_datetime_utc,
            min_available,
            after_cursor.as_deref(),
            first.unwrap_or(10) as i64,
        )?;
        Ok((time_slots.into_iter().map(|t| t.into()).collect(), total))
    }

    pub fn get_time_slots_all(&self, availability_id: i32) -> Result<Vec<TimeSlot>> {
        let time_slots = self.repository.get_time_slots_all(availability_id)?;
        Ok(time_slots.into_iter().map(|t| t.into()).collect())
    }

    const MAX_TIME_SLOTS: usize = 1000; //prevent infinite loop

    fn generate_time_slots(
        &self,
        for_availability: DbAvailability,
        daily_start_time: chrono::NaiveTime,
        daily_end_time: chrono::NaiveTime,
        interval_minutes: i64,
        daily_table_count: i32,
    ) -> Result<Vec<NewDbTimeSlot>> {
        let for_date = for_availability.date;
        // Use restaurant timezone (TODO: fetch per-restaurant); default to +08:00
        let fixed_offset = parse_tz_offset("+0800")
            .unwrap_or_else(|| chrono::FixedOffset::east_opt(8 * 3600).unwrap());
        let interval = ChronoDuration::minutes(interval_minutes);
        let mut current_time = daily_start_time;
        let mut time_slots = Vec::new();
        while current_time <= daily_end_time && time_slots.len() < Self::MAX_TIME_SLOTS {
            // Treat local time in fixed offset, then convert to UTC for storage
            let local_dt = fixed_offset
                .from_local_datetime(&for_date.and_time(current_time))
                .single()
                .expect("valid local time");
            let local_dt_end = fixed_offset
                .from_local_datetime(&for_date.and_time(current_time + interval))
                .single()
                .expect("valid local time");

            time_slots.push(NewDbTimeSlot {
                availability_id: for_availability.id,
                start_time: local_dt.with_timezone(&Utc),
                end_time: local_dt_end.with_timezone(&Utc),
                available_table_count: daily_table_count,
            });
            current_time = current_time + interval;
        }
        Ok(time_slots)
    }

    const MAX_AVAILABILITIES: usize = 1000; //prevent infinite loop

    fn generate_availabilities(
        &self,
        restaurant_id: Uuid,
        start_date: chrono::NaiveDate,
        end_date: chrono::NaiveDate,
        _daily_table_count: i32, // removed field
    ) -> Result<Vec<NewDbAvailability>> {
        let interval = ChronoDuration::days(1);
        let mut current_date = start_date;
        let mut availabilities = Vec::new();
        while current_date <= end_date && availabilities.len() < Self::MAX_AVAILABILITIES {
            availabilities.push(NewDbAvailability {
                restaurant_id,
                date: current_date,
            });
            current_date = current_date + interval;
        }
        Ok(availabilities)
    }
    /// Generate availabilities for the given window and timeslots, per restaurant
    pub fn generate_for_window(
        &self,
        restaurant_ids: &[Uuid],
        start_date: chrono::NaiveDate,
        end_date: chrono::NaiveDate,
        start_time: chrono::NaiveTime,
        end_time: chrono::NaiveTime,
        interval_minutes: i64,
        default_slot_table_count: i32,
    ) -> Result<()> {
        for rid in restaurant_ids {
            let availabilities =
                self.generate_availabilities(*rid, start_date, end_date, default_slot_table_count)?;
            self.repository.populate_availabilities(&availabilities)?;
            let availabilities = self.repository.get_availabilities_all(*rid)?;
            for availability in availabilities {
                let time_slots = self.generate_time_slots(
                    availability,
                    start_time,
                    end_time,
                    interval_minutes,
                    default_slot_table_count,
                )?;
                self.repository.populate_time_slots(&time_slots)?;
            }
        }
        Ok(())
    }

    pub fn purge_before(&self, cutoff_date: chrono::NaiveDate) -> Result<usize> {
        self.repository.delete_availabilities_before(cutoff_date)
    }
}
