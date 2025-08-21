use chrono::{DateTime, Utc};
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use diesel_derive_enum::DbEnum;
use diesel::{sql_types::{Text}, AsExpression};
use diesel_geography::types::GeogPoint;
use async_graphql::Enum;

use strum::EnumString;
use uuid::Uuid;

use crate::schema::*;

#[derive(Debug, Clone, Copy)]
pub struct PaginationOptions<'a> {
    pub after: Option<&'a String>,
    pub first: Option<i64>,
}

// Enum definitions
#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq, AsExpression, DbEnum, Serialize, Deserialize, Hash, EnumString)]
#[diesel(sql_type = Text)]
#[db_enum(existing_type_path = "crate::schema::sql_types::MealType", value_style = "SCREAMING_SNAKE_CASE")]
pub enum MealType {
    Lunch,
    Dinner,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq, AsExpression, DbEnum, Serialize, Deserialize, EnumString)]
#[diesel(sql_type = Text)]
#[db_enum(existing_type_path = "crate::schema::sql_types::SmokingPreference", value_style = "SCREAMING_SNAKE_CASE")]
pub enum SmokingPreference {
    Smoking,
    NonSmoking,
    Any,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq, AsExpression, DbEnum, Serialize, Deserialize, EnumString)]
#[diesel(sql_type = Text)]
#[db_enum(existing_type_path = "crate::schema::sql_types::SpecialPreference", value_style = "SCREAMING_SNAKE_CASE")]
pub enum SpecialPreference {
    AllYouCanEat,
    AllYouCanDrink,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq, AsExpression, DbEnum, Serialize, Deserialize, EnumString)]
#[diesel(sql_type = Text)]
#[db_enum(existing_type_path = "crate::schema::sql_types::PaymentMethod", value_style = "SCREAMING_SNAKE_CASE")]
pub enum PaymentMethod {
    Cash,
    CreditCard,
    Qr,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq, AsExpression, DbEnum, Serialize, Deserialize, EnumString)]
#[diesel(sql_type = Text)]
#[db_enum(existing_type_path = "crate::schema::sql_types::ServiceOption", value_style = "SCREAMING_SNAKE_CASE")]
pub enum ServiceOption {
    DineIn,
    Takeout,
    Delivery,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq, AsExpression, DbEnum, Serialize, Deserialize, EnumString)]
#[diesel(sql_type = Text)]
#[db_enum(existing_type_path = "crate::schema::sql_types::PriceLevel", value_style = "SCREAMING_SNAKE_CASE")]
pub enum PriceLevel {
    Unspecified,
    Free,
    Inexpensive,
    Moderate,
    Expensive,
    VeryExpensive,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq, AsExpression, DbEnum, Serialize, Deserialize, EnumString)]
#[diesel(sql_type = Text)]
#[db_enum(existing_type_path = "crate::schema::sql_types::ReservationStatus", value_style = "SCREAMING_SNAKE_CASE")]
pub enum ReservationStatus {
    Pending,
    Confirmed,
    Cancelled,
}

// Database Models (Persistence Layer)
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct DbUser {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub password_hash: Option<String>,
    pub email_verified: Option<DateTime<Utc>>,
    pub image: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(AsChangeset)]
#[diesel(table_name = users)]
pub struct UserUpdates {
    pub name: Option<String>,
    pub email: Option<String>,
    pub password_hash: Option<String>,
    pub image: Option<String>,
    pub email_verified: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = accounts)]
pub struct DbAccount {
    pub id: Uuid,
    pub user_id: Uuid,
    pub type_: String,
    pub provider: String,
    pub provider_account_id: String,
    pub refresh_token: Option<String>,
    pub access_token: Option<String>,
    pub expires_at: Option<i64>,
    pub token_type: Option<String>,
    pub scope: Option<String>,
    pub session_state: Option<String>,
    pub id_token: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = sessions)]
pub struct DbSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub session_token: String,
    pub expires: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(primary_key(identifier, token))]
#[diesel(table_name = verification_tokens)]
pub struct DbVerificationToken {
    pub identifier: String,
    pub token: String,
    pub expires: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = verification_tokens)]
pub struct NewDbVerificationToken {
    pub identifier: String,
    pub token: String,
    pub expires: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable, Selectable)]
#[diesel(table_name = restaurants)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct DbRestaurant {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub address: Option<String>,
    pub area: Option<String>,
    pub location: GeogPoint,
    pub price_level: PriceLevel,
    pub rating: BigDecimal,
    pub comment_count: i32,
    pub smoking: SmokingPreference,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub timezone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable, Selectable)]
#[diesel(primary_key(restaurant_id, meal_type))]
#[diesel(belongs_to(DbRestaurant, foreign_key = restaurant_id))]
#[diesel(table_name = restaurant_price_ranges)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct DbRestaurantPriceRange {
    pub restaurant_id: Uuid,
    pub meal_type: MealType,
    pub price_from: i32,
    pub price_to: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = cuisines)]
pub struct DbCuisine {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(primary_key(restaurant_id, cuisine_id))]
#[diesel(table_name = restaurant_cuisines)]
pub struct DbRestaurantCuisine {
    pub restaurant_id: Uuid,
    pub cuisine_id: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(primary_key(restaurant_id, special_preference))]
#[diesel(table_name = restaurant_special_preferences)]
pub struct DbRestaurantSpecialPreference {
    pub restaurant_id: Uuid,
    pub special_preference: String, // Enum stored as text
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(primary_key(restaurant_id, payment_method))]
#[diesel(table_name = restaurant_payment_methods)]
pub struct DbRestaurantPaymentMethod {
    pub restaurant_id: Uuid,
    pub payment_method: String, // Enum stored as text
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(primary_key(restaurant_id, service_option))]
#[diesel(table_name = restaurant_services)]
pub struct DbRestaurantService {
    pub restaurant_id: Uuid,
    pub service_option: String, // Will be converted to ServiceOption enum
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = restaurant_thumbnails)]
pub struct DbRestaurantThumbnail {
    pub id: i32,
    pub restaurant_id: Uuid,
    pub url: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = availabilities)]
pub struct DbAvailability {
    pub id: i32,
    pub restaurant_id: Uuid,
    pub date: chrono::NaiveDate,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = availabilities)]
pub struct NewDbAvailability {
    pub restaurant_id: Uuid,
    pub date: chrono::NaiveDate,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = time_slots)]
pub struct DbTimeSlot {
    pub id: i32,
    pub availability_id: i32,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub available_table_count: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = time_slots)]
pub struct NewDbTimeSlot {
    pub availability_id: i32,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub available_table_count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = reservations)]
pub struct DbReservation {
    pub id: i32,
    pub user_id: Uuid,
    pub restaurant_id: Uuid,
    pub time_slot_id: i32,
    pub guest_count: i32,
    pub status: ReservationStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// Insertable struct for new reservations
#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = reservations)]
pub struct NewDbReservation {
    pub user_id: Uuid,
    pub restaurant_id: Uuid,
    pub time_slot_id: i32,
    pub guest_count: i32,
    pub status: ReservationStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = reviews)]
pub struct DbReview {
    pub id: i32,
    pub user_id: Uuid,
    pub restaurant_id: Uuid,
    pub reservation_id: Option<i32>,
    pub rating: i32,
    pub content: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = review_versions)]
pub struct DbReviewVersion {
    pub id: i32,
    pub review_id: i32,
    pub version_number: i32,
    pub content: String,
    pub rating: i32,
    pub created_at: DateTime<Utc>,
}

// Insertable structs for creating new records
#[derive(Debug, Clone, Serialize, Deserialize, Insertable)]
#[diesel(table_name = users)]
pub struct NewDbUser {
    pub name: String,
    pub email: String,
    pub email_verified: Option<DateTime<Utc>>,
    pub image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Insertable)]
#[diesel(table_name = restaurants)]
pub struct NewDbRestaurant {
    pub name: String,
    pub description: Option<String>,
    pub address: Option<String>,
    pub area: Option<String>,
    pub location: GeogPoint,
    pub price_level: PriceLevel,
    pub rating: BigDecimal,
    pub comment_count: i32,
    pub timezone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Insertable)]
#[diesel(table_name = sessions)]
pub struct NewDbSession {
    pub user_id: Uuid,
    pub session_token: String,
    pub expires: DateTime<Utc>,
}

#[derive(AsChangeset, Debug, Clone, Serialize, Deserialize)]
#[diesel(table_name = sessions)]
pub struct SessionUpdates {
    pub expires: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Insertable)]
#[diesel(table_name = accounts)]
pub struct NewDbAccount {
    pub user_id: Uuid,
    pub type_: String,
    pub provider: String,
    pub provider_account_id: String,
    pub refresh_token: Option<String>,
    pub access_token: Option<String>,
    pub expires_at: Option<i64>,
    pub token_type: Option<String>,
    pub scope: Option<String>,
    pub session_state: Option<String>,
    pub id_token: Option<String>,
}

// // Associations
// impl DbRestaurant {
//     pub fn cuisines(&self, conn: &mut PgConnection) -> Result<Vec<DbCuisine>, diesel::result::Error> {
//         use crate::schema::{cuisines, restaurant_cuisines};
        
//         cuisines::table
//             .inner_join(restaurant_cuisines::table)
//             .filter(restaurant_cuisines::restaurant_id.eq(self.id))
//             .select(cuisines::all_columns)
//             .load::<DbCuisine>(conn)
//     }

//     pub fn price_ranges(&self, conn: &mut PgConnection) -> Result<Vec<DbRestaurantPriceRange>, diesel::result::Error> {
//         use crate::schema::restaurant_price_ranges;
        
//         restaurant_price_ranges::table
//             .filter(restaurant_price_ranges::restaurant_id.eq(self.id))
//             .load::<DbRestaurantPriceRange>(conn)
//     }

//     pub fn payment_methods(&self, conn: &mut PgConnection) -> Result<Vec<DbRestaurantPaymentMethod>, diesel::result::Error> {
//         use crate::schema::restaurant_payment_methods;
        
//         restaurant_payment_methods::table
//             .filter(restaurant_payment_methods::restaurant_id.eq(self.id))
//             .load::<DbRestaurantPaymentMethod>(conn)
//     }

//     pub fn thumbnails(&self, conn: &mut PgConnection) -> Result<Vec<DbRestaurantThumbnail>, diesel::result::Error> {
//         use crate::schema::restaurant_thumbnails;
        
//         restaurant_thumbnails::table
//             .filter(restaurant_thumbnails::restaurant_id.eq(self.id))
//             .order(restaurant_thumbnails::sort_order.asc())
//             .load::<DbRestaurantThumbnail>(conn)
//     }
// } 