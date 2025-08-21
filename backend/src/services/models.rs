use async_graphql::{Enum, InputObject, SimpleObject, ID};
use bigdecimal::ToPrimitive;
use diesel_geography::types::GeogPoint;
use serde::{Deserialize, Serialize};

use crate::repositories::{availability::TimeSlotDTO, models::*, reservation::ReservationDTO, restaurant::RestaurantDTO, user::{AccountDTO, SessionDTO}};
use crate::graphql::scalars::{DateTime, DateTimeISO, Date};
use chrono::FixedOffset;


#[derive(Enum, Debug, Copy, Eq, PartialEq, Clone, Serialize, Deserialize)]
pub enum SortBy {
    Distance,
    Popularity,
    Rating,
}

#[derive(Enum, Debug, Copy, Eq, PartialEq, Clone, Serialize, Deserialize)]
pub enum SortOrder {
    Asc,
    Desc,
}

#[derive(Enum, Debug, Copy, Eq, PartialEq, Clone, Serialize, Deserialize)]
pub enum SuggestionGroup {
    Cuisines,
    Restaurants,
    Areas,
}

#[derive(Enum, Debug, Copy, Eq, PartialEq, Clone, Serialize, Deserialize)]
pub enum SearchSuggestionKind {
    Search,
    Select,
}



// GraphQL Input Types
#[derive(Debug, Clone, Serialize, Deserialize, InputObject)]
#[graphql(rename_fields = "camelCase")]
pub struct PointInput {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

impl From<PointInput> for GeogPoint {
    fn from(point: PointInput) -> Self {
        GeogPoint {
            y: point.latitude.unwrap_or_default(),
            x: point.longitude.unwrap_or_default(),
            srid: Some(4326),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, InputObject)]
#[graphql(rename_fields = "camelCase")]
pub struct RestaurantFilterInput {
    // Budget
    pub min_budget: Option<f64>,
    pub max_budget: Option<f64>,
    pub meal_type: Option<MealType>,

    // Availability
    pub date_time: Option<DateTimeISO>,
    pub party_size: Option<i32>,

    // Location
    pub area: Option<String>,
    pub near: Option<PointInput>,
    pub radius_metres: Option<i32>,

    // Preferences
    pub cuisines: Option<Vec<String>>,
    pub special_preferences: Option<Vec<SpecialPreference>>,
    pub smoking: Option<SmokingPreference>,
    pub payment_methods: Option<Vec<PaymentMethod>>,
    pub services: Option<Vec<ServiceOption>>,

    // Sorting
    pub sort_by: Option<SortBy>,
    pub sort_order: Option<SortOrder>,
}

impl Default for RestaurantFilterInput {
    fn default() -> Self {
        Self {
            min_budget: None,
            max_budget: None,
            meal_type: None,
            date_time: None,
            party_size: None,
            area: None,
            near: None,
            radius_metres: None,
            cuisines: None,
            special_preferences: None,
            smoking: None,
            payment_methods: None,
            services: None,
            sort_by: Some(SortBy::Popularity),
            sort_order: Some(SortOrder::Desc),
        }
    }
}


// Auth Input Types
#[derive(Debug, Clone, Serialize, Deserialize, InputObject)]
#[graphql(rename_fields = "camelCase")]
pub struct CreateUserInput {
    pub name: Option<String>,
    pub email: String,
    pub image: Option<String>,
    pub email_verified: Option<DateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize, InputObject)]
#[graphql(rename_fields = "camelCase")]
pub struct UpdateUserInput {
    pub name: Option<String>,
    pub email: Option<String>,
    pub image: Option<String>,
    pub email_verified: Option<DateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize, InputObject)]
#[graphql(rename_fields = "camelCase")]
pub struct LinkAccountInput {
    pub type_: String,
    pub user_id: ID,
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

#[derive(Debug, Clone, Serialize, Deserialize, InputObject)]
#[graphql(rename_fields = "camelCase")]
pub struct CreateSessionInput {
    pub session_token: String,
    pub user_id: ID,
    pub expires: DateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, InputObject)]
#[graphql(rename_fields = "camelCase")]
pub struct UpdateSessionInput {
    pub expires: Option<DateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize, InputObject)]
#[graphql(rename_fields = "camelCase")]
pub struct CreateVerificationTokenInput {
    pub identifier: String,
    pub token: String,
    pub expires: DateTime,
}

// Service Models (API/GraphQL Layer)
#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct User {
    pub id: ID,
    pub name: String,
    pub email: String,
    pub image: Option<String>,
    pub email_verified: Option<DateTime>,
}

impl From<DbUser> for User {
    fn from(user: DbUser) -> Self {
        Self {
            id: user.id.into(),
            name: user.name,
            email: user.email,
            image: user.image,
            email_verified: user.email_verified.map(|d| d.into()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct Account {
    pub id: ID,
    pub type_: String,
    pub user: User,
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

impl From<AccountDTO> for Account {
    fn from(account: AccountDTO) -> Self {
        Self {
            id: account.account.id.into(),
            type_: account.account.type_,
            user: account.user.into(),
            provider: account.account.provider,
            provider_account_id: account.account.provider_account_id,
            refresh_token: account.account.refresh_token,
            access_token: account.account.access_token,
            expires_at: account.account.expires_at,
            token_type: account.account.token_type,
            scope: account.account.scope,
            session_state: account.account.session_state,
            id_token: account.account.id_token,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct Session {
    pub session_token: String,
    pub user: User,
    pub expires: DateTime,
}

impl From<SessionDTO> for Session {
    fn from(session: SessionDTO) -> Self {
        Self {
            session_token: session.session.session_token,
            user: session.user.into(),
            expires: session.session.expires.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct VerificationToken {
    pub identifier: String,
    pub token: String,
    pub expires: DateTime,
}

impl From<DbVerificationToken> for VerificationToken {
    fn from(verification_token: DbVerificationToken) -> Self {
        Self {
            identifier: verification_token.identifier,
            token: verification_token.token,
            expires: verification_token.expires.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct PriceRange {
    pub from: Option<i32>,
    pub to: Option<i32>,
    pub meal_type: MealType,
}

impl From<DbRestaurantPriceRange> for PriceRange {
    fn from(price_range: DbRestaurantPriceRange) -> Self {
        Self {
            from: Some(price_range.price_from),
            to: Some(price_range.price_to),
            meal_type: price_range.meal_type,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct Restaurant {
    pub id: ID,
    pub name: String,
    pub description: Option<String>,
    pub address: Option<String>,
    pub area: Option<String>,
    pub distance_metres: Option<f64>,
    pub price_level: PriceLevel,
    pub price_range: Vec<PriceRange>,
    pub rating: f64,
    pub cuisines: Vec<String>,
    pub payment_options: Vec<PaymentMethod>,
    pub services: Vec<ServiceOption>,
    pub smoking: SmokingPreference,
    pub thumbnails: Vec<String>,
    pub comment_count: i32,
}

impl From<RestaurantDTO> for Restaurant {
    fn from(restaurant: RestaurantDTO) -> Self {
        Self {
            id: restaurant.restaurant.id.into(),
            name: restaurant.restaurant.name,
            description: restaurant.restaurant.description,
            address: restaurant.restaurant.address,
            area: restaurant.restaurant.area,
            distance_metres: None,
            price_level: restaurant.restaurant.price_level,
            price_range: restaurant.price_ranges.into_iter().map(|price_range| price_range.into()).collect(),
            rating: restaurant.restaurant.rating.to_f64().unwrap_or(0.0),
            cuisines: restaurant.cuisines,
            payment_options: restaurant.payment_methods,
            services: restaurant.services,
            smoking: restaurant.restaurant.smoking,
            thumbnails: restaurant.thumbnails,
            comment_count: restaurant.restaurant.comment_count,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct TimeSlot {
    pub id: ID,
    pub from: DateTimeISO,
    pub to: DateTimeISO,
    pub available_table_count: i32,
}

impl From<TimeSlotDTO> for TimeSlot {
    fn from(time_slot: TimeSlotDTO) -> Self {
        Self {
            id: time_slot.id.to_string().into(),
            from: time_slot.start_time.into(),
            to: time_slot.end_time.into(),
            available_table_count: time_slot.available_table_count,
        }
    }
}

pub fn parse_tz_offset(tz: &str) -> Option<FixedOffset> {
    // Accept formats: "+08:00", "+0800", "-05:30"
    let s = tz.trim();
    if s.len() == 6 && (s.starts_with('+') || s.starts_with('-')) && &s[3..4] == ":" {
        // ±HH:MM
        let sign = if &s[0..1] == "+" { 1 } else { -1 };
        if let (Ok(h), Ok(m)) = (s[1..3].parse::<i32>(), s[4..6].parse::<i32>()) {
            return FixedOffset::east_opt(sign * (h * 3600 + m * 60));
        }
    }
    if s.len() == 5 && (s.starts_with('+') || s.starts_with('-')) {
        // ±HHMM
        let sign = if &s[0..1] == "+" { 1 } else { -1 };
        if let Ok(hhmm) = s[1..].parse::<i32>() {
            let hours = hhmm / 100;
            let minutes = hhmm % 100;
            return FixedOffset::east_opt(sign * (hours * 3600 + minutes * 60));
        }
    }
    None
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase",complex)]
pub struct Availability {
    pub id: ID,
    pub date: Date,
    // Remove time_slots field - it will be a resolver function
}

impl From<DbAvailability> for Availability {
    fn from(availability: DbAvailability) -> Self {
        Self {
            id: availability.id.to_string().into(),
            date: availability.date.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct SearchSuggestion {
    pub label: String,
    pub value: String,
    pub kind: SearchSuggestionKind,
    pub group: SuggestionGroup,
}

// Connection Types
#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct PageInfo {
    pub has_next_page: bool,
    pub has_previous_page: bool,
    pub start_cursor: String,
    pub end_cursor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct RestaurantEdge {
    pub node: Restaurant,
    pub cursor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct RestaurantConnection {
    pub edges: Vec<RestaurantEdge>,
    pub page_info: PageInfo,
    pub total_count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct TimeSlotEdge {
    pub node: TimeSlot,
    pub cursor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct TimeSlotConnection {
    pub edges: Vec<TimeSlotEdge>,
    pub page_info: PageInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct AvailabilityEdge {
    pub node: Availability,
    pub cursor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct AvailabilityConnection {
    pub edges: Vec<AvailabilityEdge>,
    pub page_info: PageInfo,
    pub end_date: Date,
}

// Default implementations
impl Default for SortBy {
    fn default() -> Self {
        SortBy::Popularity
    }
}

impl Default for SortOrder {
    fn default() -> Self {
        SortOrder::Desc
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct Reservation {
    pub id: ID,
    pub user: User,
    pub restaurant: Restaurant,
    pub time_slot: TimeSlot,
    pub guest_count: i32,
    pub status: ReservationStatus,
    pub created_at: DateTimeISO,
    pub updated_at: DateTimeISO,
}

impl From<ReservationDTO> for Reservation {
    fn from(reservation: ReservationDTO) -> Self {
        Self {
            id: reservation.reservation.id.into(),
            user: reservation.user.into(),
            restaurant: reservation.restaurant.into(),
            time_slot: reservation.time_slot.into(),
            guest_count: reservation.reservation.guest_count,
            status: reservation.reservation.status,
            created_at: reservation.reservation.created_at.into(),
            updated_at: reservation.reservation.updated_at.into(),
        }
    }
}

// Helper functions for converting database enums to GraphQL strings
pub fn meal_type_to_string(meal_type: &MealType) -> String {
    match meal_type {
        MealType::Lunch => "LUNCH".to_string(),
        MealType::Dinner => "DINNER".to_string(),
    }
}

pub fn smoking_preference_to_string(smoking: &SmokingPreference) -> String {
    match smoking {
        SmokingPreference::Smoking => "SMOKING".to_string(),
        SmokingPreference::NonSmoking => "NON_SMOKING".to_string(),
        SmokingPreference::Any => "ANY".to_string(),
    }
}

pub fn special_preference_to_string(preference: &SpecialPreference) -> String {
    match preference {
        SpecialPreference::AllYouCanEat => "ALL_YOU_CAN_EAT".to_string(),
        SpecialPreference::AllYouCanDrink => "ALL_YOU_CAN_DRINK".to_string(),
    }
}

pub fn payment_method_to_string(method: &PaymentMethod) -> String {
    match method {
        PaymentMethod::Cash => "CASH".to_string(),
        PaymentMethod::CreditCard => "CREDIT_CARD".to_string(),
        PaymentMethod::Qr => "QR".to_string(),
    }
}

pub fn service_option_to_string(option: &ServiceOption) -> String {
    match option {
        ServiceOption::DineIn => "DINE_IN".to_string(),
        ServiceOption::Takeout => "TAKEOUT".to_string(),
        ServiceOption::Delivery => "DELIVERY".to_string(),
    }
}

pub fn price_level_to_string(level: &PriceLevel) -> String {
    match level {
        PriceLevel::Unspecified => "UNSPECIFIED".to_string(),
        PriceLevel::Free => "FREE".to_string(),
        PriceLevel::Inexpensive => "INEXPENSIVE".to_string(),
        PriceLevel::Moderate => "MODERATE".to_string(),
        PriceLevel::Expensive => "EXPENSIVE".to_string(),
        PriceLevel::VeryExpensive => "VERY_EXPENSIVE".to_string(),
    }
}
