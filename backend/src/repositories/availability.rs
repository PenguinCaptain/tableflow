use crate::{paginate, parse_tz_offset};
use chrono::{DateTime, FixedOffset, Utc};
use diesel::{dsl::count_star, pg::CopyFormat, prelude::*};
use tracing::info;
use uuid::Uuid;

use crate::{
    db::Database,
    error::Result,
    repositories::models::{DbAvailability, DbTimeSlot, NewDbAvailability, NewDbTimeSlot},
};
use diesel::{sql_query, Connection};

pub struct AvailabilityRepository {
    db: Database,
}

diesel::table! {
    use diesel::sql_types::*;

    temp_availabilities (restaurant_id, date) {
        restaurant_id -> Uuid,
        date -> Date,
    }
}

diesel::table! {
    use diesel::sql_types::*;

    temp_time_slots (availability_id, start_time) {
        availability_id -> Int4,
        start_time -> Timestamp,
        end_time -> Timestamp,
        available_table_count -> Int4,
    }
}

impl AvailabilityRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    fn get_availability_query(
        restaurant_id_param: Uuid,
        from_date: chrono::NaiveDate,
    ) -> crate::schema::availabilities::BoxedQuery<'static, diesel::pg::Pg> {
        use crate::schema::availabilities::dsl::*;
        availabilities
            .filter(restaurant_id.eq(restaurant_id_param))
            .filter(date.ge(from_date))
            .into_boxed()
    }

    fn get_time_slots_query(
        availability_id_param: i32,
        after_time: DateTime<Utc>,
        min_available: i32,
    ) -> crate::schema::time_slots::BoxedQuery<'static, diesel::pg::Pg> {
        use crate::schema::time_slots::dsl::*;
        time_slots
            .filter(availability_id.eq(availability_id_param))
            .filter(start_time.gt(after_time))
            .filter(available_table_count.ge(min_available))
            .into_boxed()
    }

    pub fn get_availability(
        &self,
        restaurant_id_param: Uuid,
        from_date: chrono::NaiveDate,
        after_cursor: Option<&str>,
        limit: i64,
    ) -> Result<Vec<DbAvailability>> {
        let mut conn = self.db.get_connection()?;
        use crate::schema::availabilities::dsl::*;

        let query = Self::get_availability_query(restaurant_id_param, from_date);
        let query = if let Some(cursor_str) = after_cursor {
            let cursor = crate::repositories::pagination::AvailabilityCursor::decode(cursor_str)?;
            paginate!(
                query,
                (restaurant_id.asc(), date.asc()),
                cursor.restaurant_id,
                cursor.date
            )
        } else {
            paginate!(query, (restaurant_id.asc(), date.asc()))
        };

        let result = query
            .limit(limit)
            .load::<DbAvailability>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))?;
        Ok(result)
    }

    pub fn get_availabilities_all(&self, restaurant_id_param: Uuid) -> Result<Vec<DbAvailability>> {
        use crate::schema::availabilities::dsl::*;
        let mut conn = self.db.get_connection()?;
        let result = availabilities
            .filter(restaurant_id.eq(restaurant_id_param))
            .load::<DbAvailability>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))?;
        Ok(result)
    }

    pub fn count_availabilities(
        &self,
        restaurant_id_param: Uuid,
        from_date: chrono::NaiveDate,
    ) -> Result<i64> {
        let mut conn = self.db.get_connection()?;
        let query = Self::get_availability_query(restaurant_id_param, from_date);
        let total: i64 = query.select(count_star()).first::<i64>(&mut conn)?;
        Ok(total)
    }

    pub fn get_time_slots(
        &self,
        availability_id_param: i32,
        after_time: DateTime<Utc>,
        min_available: i32,
        after_cursor: Option<&str>,
        limit: i64,
    ) -> Result<Vec<TimeSlotDTO>> {
        let mut conn = self.db.get_connection()?;
        use crate::schema::{availabilities, restaurants};
        use crate::schema::time_slots::dsl::*;

        let query = Self::get_time_slots_query(availability_id_param, after_time, min_available);
        let query = if let Some(cursor_str) = after_cursor {
            let cursor = crate::repositories::pagination::TimeSlotCursor::decode(cursor_str)?;
            paginate!(
                query,
                (availability_id.asc(), start_time.asc()),
                cursor.availability_id,
                cursor.start_time
            )
        } else {
            paginate!(query, (availability_id.asc(), start_time.asc()))
        };

        let result = query
            .inner_join(availabilities::table.on(availability_id.eq(availabilities::id)))
            .inner_join(restaurants::table.on(availabilities::restaurant_id.eq(restaurants::id)))
            .select((time_slots::all_columns(), restaurants::timezone))
            .limit(limit)
            .load::<(DbTimeSlot, String)>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))?;
        let result = result
            .into_iter()
            .map(|(time_slot, timezone)| TimeSlotDTO::with_tz(time_slot, &timezone))
            .collect();
        Ok(result)
    }

    pub fn get_time_slots_all(&self, availability_id_param: i32) -> Result<Vec<TimeSlotDTO>> {
        use crate::schema::{availabilities, restaurants};
        use crate::schema::time_slots::dsl::*;
        let mut conn = self.db.get_connection()?;
        let result = time_slots
            .inner_join(availabilities::table.on(availability_id.eq(availabilities::id)))
            .inner_join(restaurants::table.on(availabilities::restaurant_id.eq(restaurants::id)))
            .filter(availability_id.eq(availability_id_param))
            .select((time_slots::all_columns(), restaurants::timezone))
            .load::<(DbTimeSlot, String)>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))?;
        let result = result
            .into_iter()
            .map(|(time_slot, timezone)| TimeSlotDTO::with_tz(time_slot, &timezone))
            .collect();
        Ok(result)
    }

    pub fn count_time_slots(
        &self,
        availability_id_param: i32,
        after_time: DateTime<Utc>,
        min_available: i32,
    ) -> Result<i64> {
        let mut conn = self.db.get_connection()?;
        let query = Self::get_time_slots_query(availability_id_param, after_time, min_available);
        let total: i64 = query.count().get_result(&mut conn)?;
        Ok(total)
    }

    pub fn get_availability_date_and_timezone(
        &self,
        availability_id_param: i32,
    ) -> Result<(chrono::NaiveDate, String)> {
        use crate::schema::{availabilities, restaurants};
        let mut conn = self.db.get_connection()?;
        let (date, tz) = availabilities::table
            .inner_join(restaurants::table.on(availabilities::restaurant_id.eq(restaurants::id)))
            .filter(availabilities::id.eq(availability_id_param))
            .select((availabilities::date, restaurants::timezone))
            .first::<(chrono::NaiveDate, String)>(&mut conn)?;
        Ok((date, tz))
    }

    pub fn upsert_availability(&self, new: &NewDbAvailability) -> Result<i32> {
        use crate::schema::availabilities::dsl as a;
        let mut conn = self.db.get_connection()?;
        // Insert if missing; ignore on conflict
        diesel::insert_into(a::availabilities)
            .values(new)
            .on_conflict((a::restaurant_id, a::date))
            .do_nothing()
            .execute(&mut conn)?;
        // Return the id for the existing or newly inserted row
        let id: i32 = a::availabilities
            .filter(a::restaurant_id.eq(new.restaurant_id))
            .filter(a::date.eq(new.date))
            .select(a::id)
            .first(&mut conn)?;
        Ok(id)
    }

    pub fn delete_availabilities_before(&self, cutoff_date: chrono::NaiveDate) -> Result<usize> {
        use crate::schema::availabilities::dsl::*;
        let mut conn = self.db.get_connection()?;
        let deleted =
            diesel::delete(availabilities.filter(date.lt(cutoff_date))).execute(&mut conn)?;
        Ok(deleted)
    }

    pub fn delete_time_slots_by_availability(&self, availability_id_param: i32) -> Result<usize> {
        use crate::schema::time_slots::dsl::*;
        let mut conn = self.db.get_connection()?;
        let deleted = diesel::delete(time_slots.filter(availability_id.eq(availability_id_param)))
            .execute(&mut conn)?;
        Ok(deleted)
    }

    pub fn insert_time_slots(&self, slots: &[NewDbTimeSlot]) -> Result<usize> {
        use crate::schema::time_slots::dsl::*;
        let mut conn = self.db.get_connection()?;
        let inserted = diesel::insert_into(time_slots)
            .values(slots)
            .execute(&mut conn)?;
        Ok(inserted)
    }

    pub fn populate_availabilities(&self, availabilities: &[NewDbAvailability]) -> Result<usize> {
        let mut conn = self.db.get_connection()?;
        conn.transaction(|conn| {
            sql_query("CREATE TEMP TABLE temp_availabilities (LIKE availabilities INCLUDING DEFAULTS) ON COMMIT DROP;").execute(conn)?;
            diesel::copy_from(temp_availabilities::table)
                .from_raw_data(temp_availabilities::table, |copy| {
                    for r in availabilities {
                        // date is DATE, format YYYY-MM-DD
                        let line = format!("{},{}", r.restaurant_id.to_string(), r.date.format("%Y-%m-%d"));
                        writeln!(copy, "{}", line)
                            .map_err(|e| diesel::result::Error::DeserializationError(Box::new(e)))?;
                    }
                    diesel::QueryResult::Ok(())
                })
                .with_format(CopyFormat::Csv)
                .execute(conn)?;

            let inserted = sql_query(
                "INSERT INTO availabilities (restaurant_id, date)
                 SELECT restaurant_id, date FROM temp_availabilities
                 ON CONFLICT (restaurant_id, date) DO NOTHING;",
            )
            .execute(conn).map_err(|e| {
                info!("Error inserting availabilities: {:?}", e.to_string());
                crate::error::AppError::Database(e)
            })?;
            Ok(inserted)
        })
    }

    pub fn populate_time_slots(&self, time_slots: &[NewDbTimeSlot]) -> Result<usize> {
        let mut conn = self.db.get_connection()?;
        conn.transaction(|conn| {
            sql_query("CREATE TEMP TABLE temp_time_slots (LIKE time_slots INCLUDING DEFAULTS) ON COMMIT DROP;").execute(conn)?;
            diesel::copy_from(temp_time_slots::table)
                .from_raw_data(
                    temp_time_slots::table,
                    |copy| {
                        for r in time_slots {
                            let line = format!("{},{},{},{}", r.availability_id, r.start_time.to_rfc3339(), r.end_time.to_rfc3339(), r.available_table_count);
                            writeln!(copy, "{}", line)
                                .map_err(|e| diesel::result::Error::DeserializationError(Box::new(e)))?;
                        }
                        diesel::QueryResult::Ok(())
                    },
                )
                .with_format(CopyFormat::Csv)
                .execute(conn)?;
            let inserted = sql_query(
                "INSERT INTO time_slots (availability_id, start_time, end_time, available_table_count)
                 SELECT availability_id, start_time, end_time, available_table_count FROM temp_time_slots
                 ON CONFLICT (availability_id, start_time) DO NOTHING;",
            ).execute(conn)?;
            Ok(inserted)
        })
    }
}

#[derive(Debug, Clone)]
pub struct TimeSlotDTO {
    pub id: i32,
    pub availability_id: i32,
    pub start_time: DateTime<FixedOffset>,
    pub end_time: DateTime<FixedOffset>,
    pub available_table_count: i32,
    pub timezone: String,
}

impl TimeSlotDTO {
    pub fn with_tz(time_slot: DbTimeSlot, timezone: &str) -> Self {
        let offset = parse_tz_offset(timezone).unwrap();
        Self {
            id: time_slot.id,
            availability_id: time_slot.availability_id,
            start_time: time_slot.start_time.with_timezone(&offset),
            end_time: time_slot.end_time.with_timezone(&offset),
            available_table_count: time_slot.available_table_count,
            timezone: timezone.to_string(),
        }
    }
}
