use async_graphql::{ComplexObject, Context, FieldResult};
use async_graphql::types::connection::{Connection, Edge, EmptyFields, query};
use chrono::{NaiveTime, TimeZone, Utc};
use std::sync::Arc;
use base64::{Engine as _, engine::general_purpose};


use crate::{
    services::models::*,
    services::AvailabilityService,
    graphql::scalars::{ConnectionExtras, Time}
};

#[ComplexObject]
impl Availability {
    async fn total_available_table_count(&self, ctx: &Context<'_>) -> FieldResult<i32> {
        let availability_service = ctx.data::<Arc<AvailabilityService>>()?;
        let availability_id = String::from(self.id.clone()).parse::<i32>()
            .map_err(|_| async_graphql::Error::new("Invalid availability ID"))?;
        let time_slots = availability_service
            .get_time_slots_all(availability_id)
            .map_err(|e| async_graphql::Error::new(format!("Failed to fetch time slots: {}", e)))?;
        let sum = time_slots.into_iter().fold(0, |acc, ts| acc + ts.available_table_count);
        Ok(sum)
    }
    async fn time_slots(
        &self, 
        ctx: &Context<'_>, 
        after: Option<String>,
        before: Option<String>,
        first: Option<i32>,
        last: Option<i32>,
        time_after: Option<Time>, 
        min_available: Option<i32>
     ) -> FieldResult<Connection<String, TimeSlot, ConnectionExtras, EmptyFields>> {
        let availability_service = ctx.data::<Arc<AvailabilityService>>()?;
        
        query(after, before, first, last, |after, _before, first, _last| async move {
            // Parse availability ID
            let availability_id = String::from(self.id.clone()).parse::<i32>()
                .map_err(|_| async_graphql::Error::new("Invalid availability ID"))?;
            
            // Pass NaiveTime; service composes with availability date and restaurant timezone
            let time_after_naive = time_after.map(|t| {
                let time: NaiveTime = t.into();
                time
            });
            
            // Decode cursor if provided
            let after_cursor = if let Some(cursor_str) = &after {
                // Decode the base64 cursor from async-graphql back to our cursor string
                let decoded_bytes = general_purpose::STANDARD.decode(cursor_str)
                    .map_err(|_| async_graphql::Error::new("Invalid cursor format"))?;
                let cursor_json = String::from_utf8(decoded_bytes)
                    .map_err(|_| async_graphql::Error::new("Invalid cursor encoding"))?;
                Some(cursor_json)
            } else {
                None
            };

            // Get time slots from service
            let (time_slots, total_count) = availability_service.get_time_slots(
                availability_id,
                time_after_naive,
                min_available.unwrap_or(0),
                after_cursor,
                first.map(|f| f as i64),
            ).map_err(|e| async_graphql::Error::new(format!("Failed to fetch time slots: {}", e)))?;
            
             // Create connection with totalCount (count of remaining slots from after filter)
             let has_next_page = time_slots.len() >= first.unwrap_or(10) as usize;
             let total_count = total_count as i32;
             let mut connection = Connection::with_additional_fields(
                 after.is_some(),
                 has_next_page,
                 ConnectionExtras { total_count },
             );
            
            // Generate cursors directly from nodes using natural unique constraint
            connection.edges.extend(
                time_slots.into_iter().enumerate().map(|(index, time_slot)| {
                    // Create cursor from the time slot data using (availability_id, start_time)
                    let start_time: chrono::DateTime<Utc> = time_slot.from.clone().into();
                    let cursor = crate::repositories::pagination::TimeSlotCursor {
                        availability_id: availability_id,
                        start_time: start_time,
                    };
                    let cursor_string = cursor.encode()
                        .unwrap_or_else(|_| format!("fallback_{}", index));
                    let cursor_base64 = general_purpose::STANDARD.encode(cursor_string.as_bytes());
                    
                    Edge::with_additional_fields(
                        cursor_base64,
                        time_slot, 
                        EmptyFields
                    )
                })
            );
            
            Ok::<_, async_graphql::Error>(connection)
        }).await
    }
}

// Helper struct for pagination options
#[derive(Debug, Clone)]
pub struct PaginationOptions<'a> {
    pub first: Option<i64>,
    pub after: Option<&'a String>,
}

 