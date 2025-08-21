// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "meal_type"))]
    pub struct MealType;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "payment_method"))]
    pub struct PaymentMethod;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "price_level"))]
    pub struct PriceLevel;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "reservation_status"))]
    pub struct ReservationStatus;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "service_option"))]
    pub struct ServiceOption;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "smoking_preference"))]
    pub struct SmokingPreference;

    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "special_preference"))]
    pub struct SpecialPreference;
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    accounts (id) {
        id -> Uuid,
        user_id -> Uuid,
        #[sql_name = "type"]
        type_ -> Text,
        provider -> Text,
        provider_account_id -> Text,
        refresh_token -> Nullable<Text>,
        access_token -> Nullable<Text>,
        expires_at -> Nullable<Int8>,
        token_type -> Nullable<Text>,
        scope -> Nullable<Text>,
        session_state -> Nullable<Text>,
        id_token -> Nullable<Text>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    availabilities (id) {
        id -> Int4,
        restaurant_id -> Uuid,
        date -> Date,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    cuisines (id) {
        id -> Int4,
        name -> Text,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;
    use super::sql_types::ReservationStatus;

    reservations (id) {
        id -> Int4,
        user_id -> Uuid,
        restaurant_id -> Uuid,
        time_slot_id -> Int4,
        guest_count -> Int4,
        status -> ReservationStatus,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    restaurant_cuisines (restaurant_id, cuisine_id) {
        restaurant_id -> Uuid,
        cuisine_id -> Int4,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;
    use super::sql_types::PaymentMethod;

    restaurant_payment_methods (restaurant_id, payment_method) {
        restaurant_id -> Uuid,
        payment_method -> PaymentMethod,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;
    use super::sql_types::MealType;

    restaurant_price_ranges (restaurant_id, meal_type) {
        restaurant_id -> Uuid,
        meal_type -> MealType,
        price_from -> Int4,
        price_to -> Int4,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;
    use super::sql_types::ServiceOption;

    restaurant_services (restaurant_id, service_option) {
        restaurant_id -> Uuid,
        service_option -> ServiceOption,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;
    use super::sql_types::SpecialPreference;

    restaurant_special_preferences (restaurant_id, special_preference) {
        restaurant_id -> Uuid,
        special_preference -> SpecialPreference,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    restaurant_thumbnails (id) {
        id -> Int4,
        restaurant_id -> Uuid,
        url -> Text,
        sort_order -> Int4,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;
    use super::sql_types::PriceLevel;
    use super::sql_types::SmokingPreference;

    restaurants (id) {
        id -> Uuid,
        name -> Text,
        description -> Nullable<Text>,
        address -> Nullable<Text>,
        area -> Nullable<Text>,
        location -> Geography,
        price_level -> PriceLevel,
        rating -> Numeric,
        comment_count -> Int4,
        smoking -> SmokingPreference,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        timezone -> Text,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    review_versions (id) {
        id -> Int4,
        review_id -> Int4,
        version_number -> Int4,
        content -> Text,
        rating -> Int4,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    reviews (id) {
        id -> Int4,
        user_id -> Uuid,
        restaurant_id -> Uuid,
        reservation_id -> Nullable<Int4>,
        rating -> Int4,
        content -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    sessions (id) {
        id -> Uuid,
        user_id -> Uuid,
        session_token -> Text,
        expires -> Timestamptz,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    spatial_ref_sys (srid) {
        srid -> Int4,
        #[max_length = 256]
        auth_name -> Nullable<Varchar>,
        auth_srid -> Nullable<Int4>,
        #[max_length = 2048]
        srtext -> Nullable<Varchar>,
        #[max_length = 2048]
        proj4text -> Nullable<Varchar>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    time_slots (id) {
        id -> Int4,
        availability_id -> Int4,
        start_time -> Timestamptz,
        end_time -> Timestamptz,
        available_table_count -> Int4,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    users (id) {
        id -> Uuid,
        name -> Text,
        email -> Text,
        password_hash -> Nullable<Text>,
        email_verified -> Nullable<Timestamptz>,
        image -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use diesel_geography::sql_types::*;

    verification_tokens (identifier, token) {
        identifier -> Text,
        token -> Text,
        expires -> Timestamptz,
        created_at -> Timestamptz,
    }
}

diesel::joinable!(accounts -> users (user_id));
diesel::joinable!(availabilities -> restaurants (restaurant_id));
diesel::joinable!(reservations -> restaurants (restaurant_id));
diesel::joinable!(reservations -> time_slots (time_slot_id));
diesel::joinable!(reservations -> users (user_id));
diesel::joinable!(restaurant_cuisines -> cuisines (cuisine_id));
diesel::joinable!(restaurant_cuisines -> restaurants (restaurant_id));
diesel::joinable!(restaurant_payment_methods -> restaurants (restaurant_id));
diesel::joinable!(restaurant_price_ranges -> restaurants (restaurant_id));
diesel::joinable!(restaurant_services -> restaurants (restaurant_id));
diesel::joinable!(restaurant_special_preferences -> restaurants (restaurant_id));
diesel::joinable!(restaurant_thumbnails -> restaurants (restaurant_id));
diesel::joinable!(review_versions -> reviews (review_id));
diesel::joinable!(reviews -> reservations (reservation_id));
diesel::joinable!(reviews -> restaurants (restaurant_id));
diesel::joinable!(reviews -> users (user_id));
diesel::joinable!(sessions -> users (user_id));
diesel::joinable!(time_slots -> availabilities (availability_id));

diesel::allow_tables_to_appear_in_same_query!(
    accounts,
    availabilities,
    cuisines,
    reservations,
    restaurant_cuisines,
    restaurant_payment_methods,
    restaurant_price_ranges,
    restaurant_services,
    restaurant_special_preferences,
    restaurant_thumbnails,
    restaurants,
    review_versions,
    reviews,
    sessions,
    spatial_ref_sys,
    time_slots,
    users,
    verification_tokens,
);
