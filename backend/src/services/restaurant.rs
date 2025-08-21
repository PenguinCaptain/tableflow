use crate::{
    error::Result,
    repositories::restaurant::{RestaurantRepository, SearchOptions},
    services::models::*,
};
use uuid::Uuid;

/// Restaurant service for managing restaurant data and operations
pub struct RestaurantService {
    repository: RestaurantRepository,
}

impl RestaurantService {
    pub fn new(repository: RestaurantRepository) -> Self {
        Self { repository }
    }

    /// Get a restaurant by ID
    pub fn get_restaurant(&self, id: Uuid) -> Result<Option<Restaurant>> {
        self.repository
            .get_restaurant(id)
            .map(|restaurant| restaurant.map(|restaurant| restaurant.into()))
    }

    /// Search restaurants with cursor pagination
    pub fn search_restaurants(
        &self,
        filter: Option<RestaurantFilterInput>,
        keyword: Option<String>,
        after_cursor: Option<String>,
        first: Option<i64>,
    ) -> Result<(Vec<Restaurant>, Vec<String>, i64)> {
        let filter = filter.unwrap_or_default();
        let search_options = SearchOptions::with_filter_input(keyword, filter);

        // Get total count before fetching paginated list
        let total = self.repository.count_restaurants(search_options.clone())?;

        let (restaurants, cursors) = self.repository.search_restaurants(
            search_options,
            after_cursor.as_deref(),
            first.unwrap_or(20) as i64,
        )?;

        let restaurant_list: Vec<Restaurant> = restaurants.into_iter().map(|r| r.into()).collect();
        let cursor_strings: Vec<String> = cursors
            .into_iter()
            .map(|c| c.encode())
            .collect::<Result<Vec<_>>>()?;

        Ok((restaurant_list, cursor_strings, total))
    }

    const RESTAURANT_SUGGESTION_LIMIT: i64 = 10;
    const CUISINE_SUGGESTION_LIMIT: i64 = 5;
    const AREA_SUGGESTION_LIMIT: i64 = 5;

    /// Search for suggestions
    pub fn search_suggestions(
        &self,
        keyword: &str,
        filter: Option<RestaurantFilterInput>,
    ) -> Result<Vec<SearchSuggestion>> {
        let filter = filter.unwrap_or_default();
        let options = SearchOptions::with_filter_input(Some(keyword.to_string()), filter);

        let mut suggestions: Vec<SearchSuggestion> = Vec::new();

        if !keyword.is_empty() {
            let (restaurants, _cursors) = self.repository.search_restaurants(
                options,
                None,
                Self::RESTAURANT_SUGGESTION_LIMIT,
            )?;
            suggestions.extend(
                restaurants
                    .into_iter()
                    .map(|dto| SearchSuggestion {
                        label: dto.restaurant.name.clone(),
                        value: dto.restaurant.name,
                        kind: SearchSuggestionKind::Search,
                        group: SuggestionGroup::Restaurants,
                    })
                    .collect::<Vec<_>>(),
            );
        }

        let cuisines: Vec<String> = self
            .repository
            .search_cuisines(keyword, Self::CUISINE_SUGGESTION_LIMIT)?;
        suggestions.extend(cuisines.into_iter().map(|name| SearchSuggestion {
            label: name.clone(),
            value: name,
            kind: SearchSuggestionKind::Select,
            group: SuggestionGroup::Cuisines,
        }));

        let areas: Vec<String> = self
            .repository
            .search_areas(keyword, Self::AREA_SUGGESTION_LIMIT)?;
        suggestions.extend(areas.into_iter().map(|area| SearchSuggestion {
            label: area.clone(),
            value: area,
            kind: SearchSuggestionKind::Select,
            group: SuggestionGroup::Areas,
        }));

        Ok(suggestions)
    }
}
