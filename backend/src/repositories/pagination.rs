use base64::{Engine as _, engine::general_purpose};
use serde::{Deserialize, Serialize};
use serde::de::DeserializeOwned;
use uuid::Uuid;
use crate::repositories::models::*;
use crate::services::SortBy;
use crate::error::{Result, AppError};

/// Cursor for restaurant pagination based on different sorting strategies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RestaurantCursor {
    /// Cursor for popularity-based sorting (comment_count + id)
    Popularity { comment_count: i32, id: Uuid },
    /// Cursor for rating-based sorting (rating + id)  
    Rating { rating: String, id: Uuid }, // Using String to preserve exact decimal representation
    /// Cursor for distance-based sorting (distance + id)
    Distance { distance: f64, id: Uuid },
}

/// Generic trait to encode/decode cursors as base64-encoded JSON
pub trait CursorCodec: Serialize + DeserializeOwned + Sized {
    /// Encode value to base64 string
    fn encode(&self) -> Result<String> {
        let json = serde_json::to_string(self)
            .map_err(|e| AppError::Validation(format!("Failed to serialize cursor: {}", e)))?;
        Ok(general_purpose::STANDARD.encode(json.as_bytes()))
    }

    /// Decode value from base64 string
    fn decode(cursor: &str) -> Result<Self> {
        let bytes = general_purpose::STANDARD
            .decode(cursor)
            .map_err(|e| AppError::Validation(format!("Failed to decode cursor: {}", e)))?;
        let json = String::from_utf8(bytes)
            .map_err(|e| AppError::Validation(format!("Invalid cursor format: {}", e)))?;
        serde_json::from_str(&json)
            .map_err(|e| AppError::Validation(format!("Failed to parse cursor: {}", e)))
    }
}

impl<T> CursorCodec for T where T: Serialize + DeserializeOwned {}

/// Cursor for availability pagination (restaurant_id + date) - using natural unique constraint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvailabilityCursor {
    pub restaurant_id: uuid::Uuid,
    pub date: chrono::NaiveDate,
}

/// Cursor for time slot pagination (availability_id + start_time) - using natural unique constraint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSlotCursor {
    pub availability_id: i32,
    pub start_time: chrono::DateTime<chrono::Utc>,
}

/// Utility functions for cursor encoding/decoding
impl RestaurantCursor {
    /// Create a cursor from a restaurant and sort type
    pub fn from_restaurant(restaurant: &DbRestaurant, sort_by: SortBy, distance: Option<f64>) -> Self {
        match sort_by {
            SortBy::Popularity => RestaurantCursor::Popularity {
                comment_count: restaurant.comment_count,
                id: restaurant.id,
            },
            SortBy::Rating => RestaurantCursor::Rating {
                rating: restaurant.rating.to_string(),
                id: restaurant.id,
            },
            SortBy::Distance => RestaurantCursor::Distance {
                distance: distance.unwrap_or(0.0),
                id: restaurant.id,
            },
        }
    }

    /// Encode cursor to base64 string (delegates to `CursorCodec`)
    pub fn encode(&self) -> Result<String> { <Self as CursorCodec>::encode(self) }

    /// Decode cursor from base64 string (delegates to `CursorCodec`)
    pub fn decode(cursor: &str) -> Result<Self> { <Self as CursorCodec>::decode(cursor) }
}

impl AvailabilityCursor {
    /// Create cursor from availability using natural unique constraint (restaurant_id, date)
    pub fn from_availability(availability: &DbAvailability) -> Self {
        Self {
            restaurant_id: availability.restaurant_id,
            date: availability.date,
        }
    }

    /// Encode cursor to base64 string (delegates to `CursorCodec`)
    pub fn encode(&self) -> Result<String> { <Self as CursorCodec>::encode(self) }

    /// Decode cursor from base64 string (delegates to `CursorCodec`)
    pub fn decode(cursor: &str) -> Result<Self> { <Self as CursorCodec>::decode(cursor) }
}

impl TimeSlotCursor {
    /// Create cursor from time slot using natural unique constraint (availability_id, start_time)
    pub fn from_time_slot(time_slot: &DbTimeSlot) -> Self {
        Self {
            availability_id: time_slot.availability_id,
            start_time: time_slot.start_time,
        }
    }

    /// Encode cursor to base64 string (delegates to `CursorCodec`)
    pub fn encode(&self) -> Result<String> { <Self as CursorCodec>::encode(self) }

    /// Decode cursor from base64 string (delegates to `CursorCodec`)
    pub fn decode(cursor: &str) -> Result<Self> { <Self as CursorCodec>::decode(cursor) }
}

// Internal: build lexicographic "after" predicate from an ordering spec and value list
#[macro_export]
macro_rules! __lex_after {
    // Single key
    ( ($a:ident . asc ()), $va:expr ) => ( $a.gt($va) );
    ( ($a:ident . desc ()), $va:expr ) => ( $a.lt($va) );
    // Recursive: asc + rest
    ( ($a:ident . asc (), $($rest:tt)*), $va:expr, $($vrest:expr),+ ) => (
        $a.gt($va).or($a.eq($va).and($crate::__lex_after!(($($rest)*), $($vrest),+)))
    );
    // Recursive: desc + rest
    ( ($a:ident . desc (), $($rest:tt)*), $va:expr, $($vrest:expr),+ ) => (
        $a.lt($va).or($a.eq($va).and($crate::__lex_after!(($($rest)*), $($vrest),+)))
    );
}

// Internal: start with order_by then filling the arguments
#[macro_export]
macro_rules! __order_chain_start {
    ($query:expr, ($a:ident . asc ())) => { $query.order_by($a.asc()) };
    ($query:expr, ($a:ident . desc ())) => { $query.order_by($a.desc()) };
    ($query:expr, ($a:ident . asc (), $($rest:tt)*)) => {
        $query.order_by(($a.asc(), $crate::__order_chain_rest!($($rest)*)))
    };
    ($query:expr, ($a:ident . desc (), $($rest:tt)*)) => {
        $query.order_by(($a.desc(), $crate::__order_chain_rest!($($rest)*)))
    };
}

#[macro_export]
macro_rules! __order_chain_rest {
    (()) => { };
    ($a:ident . asc ()) => { $a.asc() };
    ($a:ident . desc ()) => { $a.desc() };
    ($a:ident . asc (), $($rest:tt)*) => {
        $crate::__order_chain_rest!($a.asc(), ($($rest)*))
    };
    ($a:ident . desc (), $($rest:tt)*) => {
        $crate::__order_chain_rest!($a.desc(), ($($rest)*))
    };
}

#[macro_export]
macro_rules! paginate {
    // Order only
    ($query:expr, ($($spec:tt)*)) => (
        $crate::__order_chain_start!($query, ($($spec)*))
    );
    // Filter + order
    ($query:expr, ($($spec:tt)*), $($vals:expr),+ $(,)?) => (
        $crate::__order_chain_start!( $query.filter($crate::__lex_after!(($($spec)*), $($vals),+)), ($($spec)*) )
    );
}

pub(crate) use paginate;