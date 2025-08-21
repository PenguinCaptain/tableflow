use crate::{
    db::Database,
    error::Result,
    repositories::{models::{PaymentMethod, ServiceOption, SpecialPreference, *}, pagination::*},
    services::{SortBy, SortOrder},
    RestaurantFilterInput,
};
use bigdecimal::{BigDecimal, FromPrimitive};
use chrono::{DateTime, Utc};
use diesel::{dsl::sql, prelude::*, sql_types::Double, BoolExpressionMethods};
use diesel_geography::{sql_types::Geography, types::GeogPoint};
use uuid::Uuid;

/// Repository for restaurant data access with complex joins
pub struct RestaurantRepository {
    db: Database,
}

macro_rules! opt_filter {
    // Single-value option filter
    ($q:expr, $opt:expr, $filter:expr) => {{
        if let Some(val) = $opt {
            $q.filter($filter(val))
        } else {
            $q
        }
    }};

    // Multi-value option filter
    ($q:expr, $opt:expr, $subjoin:expr, $filter:expr) => {
        if let Some(ref vals) = $opt {
            let sub = $subjoin.filter($filter(vals));
            $q.filter(diesel::dsl::exists(sub))
        } else {
            $q
        }
    };
}

macro_rules! apply_restaurant_filters {
    ($query:expr, $options:expr) => {{
        use crate::schema::restaurants::dsl::*;
        use crate::schema::{
            availabilities, cuisines, restaurant_cuisines, restaurant_payment_methods,
            restaurant_price_ranges, restaurant_services, restaurant_special_preferences,
            time_slots,
        };
        use diesel::dsl::exists;
        use diesel::dsl::sql as dsl_sql;
        let q = $query;
        let q = opt_filter!(q, &$options.keyword, |kw| name.ilike(format!("%{}%", kw)));
        let q = opt_filter!(q, &$options.area_filter, |a| area.eq(a));
        let q = opt_filter!(q, $options.smoking, |sm| smoking.eq(sm));

        let q = if $options.meal_type.is_some()
            || $options.min_budget.is_some()
            || $options.max_budget.is_some()
        {
            let mut has_filter = false;
            let mut sub = restaurant_price_ranges::table.into_boxed::<diesel::pg::Pg>();
            if let Some(meal) = $options.meal_type {
                sub = sub.filter(restaurant_price_ranges::meal_type.eq(meal));
                has_filter = true;
            }
            if let Some(min) = $options.min_budget {
                sub = sub.filter(restaurant_price_ranges::price_from.ge(min as i32));
                has_filter = true;
            }
            if let Some(max) = $options.max_budget {
                sub = sub.filter(restaurant_price_ranges::price_to.le(max as i32));
                has_filter = true;
            }

            let sub_ids = sub.select(restaurant_price_ranges::restaurant_id);

            if has_filter {
                q.filter(id.eq_any(sub_ids))
            } else {
                q
            }
        } else {
            q
        };

        let q = opt_filter!(
            q,
            $options.cuisines,
            restaurant_cuisines::table
                .inner_join(cuisines::table.on(restaurant_cuisines::cuisine_id.eq(cuisines::id)))
                .filter(restaurant_cuisines::restaurant_id.eq(id)),
            |vals| cuisines::name.eq_any(vals)
        );

        let q = opt_filter!(
            q,
            $options.special_preferences,
            restaurant_special_preferences::table
                .filter(restaurant_special_preferences::restaurant_id.eq(id)),
            |vals| restaurant_special_preferences::special_preference.eq_any(vals)
        );

        // Payment methods
        let q = opt_filter!(
            q,
            $options.payment_methods,
            restaurant_payment_methods::table
                .filter(restaurant_payment_methods::restaurant_id.eq(id)),
            |vals| restaurant_payment_methods::payment_method.eq_any(vals)
        );

        // Service options
        let q = opt_filter!(
            q,
            $options.services,
            restaurant_services::table.filter(restaurant_services::restaurant_id.eq(id)),
            |vals| restaurant_services::service_option.eq_any(vals)
        );

        // Radius filter around near
        let q = if let (Some(geog), Some(radius)) = ($options.near.clone(), $options.radius_metres)
        {
            let distance_expr =
                dsl_sql::<Double>("ST_Distance(location, $1)").bind::<Geography, _>(geog);
            q.filter(distance_expr.le(radius as f64))
        } else {
            q
        };

        // Determine cutoff (given time or now)
        let cutoff_dt = $options.date_time.unwrap_or_else(Utc::now);
        use diesel::dsl::not;
        let any_timeslot = exists(
            time_slots::table
                .inner_join(
                    availabilities::table.on(time_slots::availability_id.eq(availabilities::id)),
                )
                .filter(availabilities::restaurant_id.eq(id)),
        );

        let after_cutoff = exists(
            time_slots::table
                .inner_join(
                    availabilities::table.on(time_slots::availability_id.eq(availabilities::id)),
                )
                .filter(availabilities::restaurant_id.eq(id))
                .filter(time_slots::start_time.ge(cutoff_dt)),
        );

        let q = if let Some(size) = $options.party_size {
            let party_size_filter = exists(
                time_slots::table
                    .inner_join(
                        availabilities::table
                            .on(time_slots::availability_id.eq(availabilities::id)),
                    )
                    .filter(availabilities::restaurant_id.eq(id))
                    .filter(time_slots::start_time.ge(cutoff_dt))
                    .filter(time_slots::available_table_count.ge(size)),
            );
            q.filter(party_size_filter.or(not(any_timeslot)))
        } else {
            q.filter(after_cutoff.or(not(any_timeslot)))
        };
        // Note: skip spatial `within` filter here; distance-based ordering is handled elsewhere
        q
    }};
}

fn get_restaurant_query<'a>(
    options: &'a SearchOptions,
) -> crate::schema::restaurants::BoxedQuery<'a, diesel::pg::Pg> {
    use crate::schema::restaurants::dsl::*;

    let query = restaurants.into_boxed::<diesel::pg::Pg>();
    let query = apply_restaurant_filters!(query, options);
    query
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

impl RestaurantRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn get_price_ranges(
        &self,
        restaurant_id_param: Uuid,
    ) -> Result<Vec<DbRestaurantPriceRange>> {
        use crate::schema::restaurant_price_ranges::dsl::*;
        let mut conn = self.db.get_connection()?;
        restaurant_price_ranges
            .filter(restaurant_id.eq(restaurant_id_param))
            .load::<DbRestaurantPriceRange>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))
    }

    /// Get restaurant with all related data in a single query
    pub fn get_restaurant(&self, restaurant_id: Uuid) -> Result<Option<RestaurantDTO>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::{
            cuisines, restaurant_cuisines, restaurant_payment_methods, restaurant_services,
            restaurant_special_preferences, restaurant_thumbnails, restaurants,
        };

        // Get the main restaurant
        let restaurant = restaurants::table
            .filter(restaurants::id.eq(restaurant_id))
            .first::<DbRestaurant>(&mut conn)
            .optional()?;

        match restaurant {
            Some(restaurant) => {
                // Get cuisines
                let cuisines = cuisines::table
                    .inner_join(restaurant_cuisines::table)
                    .filter(restaurant_cuisines::restaurant_id.eq(restaurant_id))
                    .select(cuisines::name)
                    .load::<String>(&mut conn)?;

                // Get price ranges
                let price_ranges = self.get_price_ranges(restaurant_id)?;

                // Get payment methods
                let payment_methods = restaurant_payment_methods::table
                    .filter(restaurant_payment_methods::restaurant_id.eq(restaurant_id))
                    .select(restaurant_payment_methods::payment_method)
                    .load::<PaymentMethod>(&mut conn)?;

                // Get services
                let services = restaurant_services::table
                    .filter(restaurant_services::restaurant_id.eq(restaurant_id))
                    .select(restaurant_services::service_option)
                    .load::<ServiceOption>(&mut conn)?;

                // Get special preferences
                let special_preferences = restaurant_special_preferences::table
                    .filter(restaurant_special_preferences::restaurant_id.eq(restaurant_id))
                    .select(restaurant_special_preferences::special_preference)
                    .load::<SpecialPreference>(&mut conn)?;

                // Get thumbnails
                let thumbnails = restaurant_thumbnails::table
                    .filter(restaurant_thumbnails::restaurant_id.eq(restaurant_id))
                    .order(restaurant_thumbnails::sort_order.asc())
                    .select(restaurant_thumbnails::url)
                    .load::<String>(&mut conn)?;

                Ok(Some(RestaurantDTO {
                    restaurant,
                    cuisines,
                    price_ranges,
                    thumbnails,
                    payment_methods,
                    services,
                    special_preferences,
                }))
            }
            None => Ok(None),
        }
    }

    /// Search restaurants with proper cursor pagination and ordering
    pub fn search_restaurants(
        &self,
        options: SearchOptions,
        after_cursor: Option<&str>,
        limit: i64,
    ) -> Result<(Vec<RestaurantDTO>, Vec<RestaurantCursor>)> {
        let mut conn = self.db.get_connection()?;
        use crate::schema::restaurants::dsl::*;

        let mut query = get_restaurant_query(&options);

        let geogpoint: Option<GeogPoint> = options.near.clone().map(|p| p.into());

        // Apply cursor-based WHERE clause if cursor is provided
        query = if let Some(cursor_str) = after_cursor {
            let cursor = RestaurantCursor::decode(cursor_str)?;
            match (&cursor, &options.sort_by, &options.sort_order) {
                (
                    RestaurantCursor::Popularity {
                        comment_count: cursor_count,
                        id: cursor_id,
                    },
                    SortBy::Popularity,
                    sort_order,
                ) => match sort_order {
                    SortOrder::Desc => paginate!(
                        query,
                        (comment_count.desc(), id.desc()),
                        *cursor_count,
                        *cursor_id
                    ),
                    SortOrder::Asc => paginate!(
                        query,
                        (comment_count.asc(), id.asc()),
                        *cursor_count,
                        *cursor_id
                    ),
                },
                (
                    RestaurantCursor::Rating {
                        rating: cursor_rating,
                        id: cursor_id,
                    },
                    SortBy::Rating,
                    sort_order,
                ) => {
                    let cursor_rating_decimal = cursor_rating.parse::<f64>().map_err(|_| {
                        crate::error::AppError::Validation("Invalid rating in cursor".to_string())
                    })?;
                    let rating_decimal =
                        BigDecimal::from_f64(cursor_rating_decimal).ok_or_else(|| {
                            crate::error::AppError::Validation("Invalid rating value".to_string())
                        })?;
                    match sort_order {
                        SortOrder::Desc => paginate!(
                            query,
                            (rating.desc(), id.desc()),
                            rating_decimal.clone(),
                            *cursor_id
                        ),
                        SortOrder::Asc => paginate!(
                            query,
                            (rating.asc(), id.asc()),
                            rating_decimal.clone(),
                            *cursor_id
                        ),
                    }
                }
                (
                    RestaurantCursor::Distance {
                        distance: cursor_distance,
                        id: cursor_id,
                    },
                    SortBy::Distance,
                    sort_order,
                ) => {
                    if let Some(geogpoint) = &geogpoint {
                        let distance_expr = || {
                            sql::<Double>("ST_Distance(location, $1)")
                                .bind::<Geography, _>(geogpoint.clone())
                        };
                        match sort_order {
                            // TODO: use paginate! macro
                            SortOrder::Asc => {
                                (query.filter(distance_expr().gt(*cursor_distance).or(
                                    distance_expr().eq(*cursor_distance).and(id.gt(*cursor_id)),
                                )))
                                .order_by((distance_expr().asc(), id.asc()))
                            }

                            SortOrder::Desc => {
                                (query.filter(distance_expr().lt(*cursor_distance).or(
                                    distance_expr().eq(*cursor_distance).and(id.lt(*cursor_id)),
                                )))
                                .order_by((distance_expr().desc(), id.desc()))
                            }
                        }
                    } else {
                        query
                    }
                }
                _ => {
                    return Err(crate::error::AppError::Validation(
                        "Cursor type doesn't match sort strategy".to_string(),
                    ));
                }
            }
        } else {
            // No cursor
            match (&options.sort_by, &options.sort_order) {
                (SortBy::Popularity, SortOrder::Desc) => {
                    paginate!(query, (comment_count.desc(), id.desc()))
                }
                (SortBy::Popularity, SortOrder::Asc) => {
                    paginate!(query, (comment_count.asc(), id.asc()))
                }
                (SortBy::Rating, SortOrder::Desc) => paginate!(query, (rating.desc(), id.desc())),
                (SortBy::Rating, SortOrder::Asc) => paginate!(query, (rating.asc(), id.asc())),
                (SortBy::Distance, sort_order) => {
                    if let Some(geogpoint) = &geogpoint {
                        let order_distance = sql::<Double>("ST_Distance(location, $1)")
                            .bind::<Geography, _>(geogpoint.clone());
                        match sort_order {
                            SortOrder::Asc => paginate!(query, (order_distance.asc(), id.asc())),
                            SortOrder::Desc => paginate!(query, (order_distance.desc(), id.desc())),
                        }
                    } else {
                        query
                    }
                }
            }
        };

        query = query.limit(limit);

        let result: Vec<(Uuid, Option<f64>)> = match (options.sort_by, geogpoint) {
            (SortBy::Distance, Some(geogpoint)) => {
                let base_expr = sql::<Double>("ST_Distance(location, $1)")
                    .bind::<Geography, _>(geogpoint.clone());
                query
                    .select((id, base_expr.nullable()))
                    .load::<(Uuid, Option<f64>)>(&mut conn)?
            }
            _ => query
                .select(id)
                .load::<Uuid>(&mut conn)?
                .into_iter()
                .map(|_id| (_id, None))
                .collect(),
        };

        // Load related data for each restaurant and create cursors
        let mut results = Vec::new();
        let mut cursors = Vec::new();

        for (restaurant_id, distance) in result.into_iter() {
            let details = self.get_restaurant(restaurant_id)?;
            if let Some(details) = details {
                cursors.push(RestaurantCursor::from_restaurant(
                    &details.restaurant,
                    options.sort_by,
                    distance.clone(),
                ));
                results.push(details)
            }
        }

        Ok((results, cursors))
    }

    pub fn count_restaurants(&self, options: SearchOptions) -> Result<i64> {
        let mut conn = self.db.get_connection()?;
        use crate::schema::restaurants;
        let query = get_restaurant_query(&options);
        let total: i64 = query
            .select(diesel::dsl::count_distinct(restaurants::id))
            .get_result(&mut conn)?;
        Ok(total)
    }

    pub fn count_time_slots(
        &self,
        availability_id_param: i32,
        after_time: DateTime<Utc>,
        min_available: i32,
    ) -> Result<i64> {
        let mut conn = self.db.get_connection()?;
        let query = get_time_slots_query(availability_id_param, after_time, min_available);
        let total: i64 = query.count().get_result(&mut conn)?;
        Ok(total)
    }

    /// Search cuisines by keyword (ILIKE), limiting results
    pub fn search_cuisines(&self, keyword: &str, limit_count: i64) -> Result<Vec<String>> {
        use crate::schema::cuisines::dsl as c;
        let mut conn = self.db.get_connection()?;
        let rows: Vec<String> = c::cuisines
            .filter(c::name.ilike(format!("%{}%", keyword)))
            .select(c::name)
            .limit(limit_count)
            .load(&mut conn)?;
        Ok(rows)
    }

    /// Search distinct areas by keyword (ILIKE), limiting results
    pub fn search_areas(&self, keyword: &str, limit_count: i64) -> Result<Vec<String>> {
        use crate::schema::restaurants::dsl as r;
        let mut conn = self.db.get_connection()?;
        let rows: Vec<Option<String>> = r::restaurants
            .filter(r::area.is_not_null())
            .filter(r::area.ilike(format!("%{}%", keyword)))
            .select(r::area)
            .distinct()
            .limit(limit_count)
            .load(&mut conn)?;
        Ok(rows.into_iter().flatten().collect())
    }

    // Generation helpers
    pub fn list_restaurant_ids(&self) -> Result<Vec<Uuid>> {
        use crate::schema::restaurants::dsl::*;
        let mut conn = self.db.get_connection()?;
        let ids = restaurants.select(id).load::<Uuid>(&mut conn)?;
        Ok(ids)
    }
}

#[derive(Debug, Clone)]
pub struct SearchOptions {
    pub keyword: Option<String>,
    pub area_filter: Option<String>,
    pub meal_type: Option<MealType>,
    pub min_budget: Option<f64>,
    pub max_budget: Option<f64>,
    pub near: Option<GeogPoint>,
    pub radius_metres: Option<i32>,
    pub cuisines: Option<Vec<String>>,
    pub special_preferences: Option<Vec<SpecialPreference>>,
    pub smoking: Option<SmokingPreference>,
    pub payment_methods: Option<Vec<PaymentMethod>>,
    pub services: Option<Vec<ServiceOption>>,
    pub date_time: Option<chrono::DateTime<Utc>>,
    pub party_size: Option<i32>,
    pub sort_by: SortBy,
    pub sort_order: SortOrder,
}

impl SearchOptions {

    pub fn with_filter_input(keyword: Option<String>, filter: RestaurantFilterInput) -> Self {
        Self {
            keyword,
            area_filter: filter.area,
            meal_type: filter.meal_type,
            min_budget: filter.min_budget,
            max_budget: filter.max_budget,
            near: filter.near.map(|p| p.into()),
            radius_metres: filter.radius_metres,
            cuisines: filter.cuisines,
            special_preferences: filter.special_preferences,
            smoking: filter.smoking,
            payment_methods: filter.payment_methods,
            services: filter.services,
            date_time: filter.date_time.map(|dt| dt.into()),
            party_size: filter.party_size,
            sort_by: filter.sort_by.unwrap_or(SortBy::Popularity),
            sort_order: filter.sort_order.unwrap_or(SortOrder::Desc),
        }
    }
}

// Composite data structures for joined results
#[derive(Debug, Clone)]
pub struct RestaurantDTO {
    pub restaurant: DbRestaurant,
    pub cuisines: Vec<String>,
    pub price_ranges: Vec<DbRestaurantPriceRange>,
    pub thumbnails: Vec<String>,
    pub payment_methods: Vec<PaymentMethod>,
    pub services: Vec<ServiceOption>,
    pub special_preferences: Vec<SpecialPreference>,
}
