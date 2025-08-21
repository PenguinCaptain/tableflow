import { graphql, http, HttpResponse, passthrough } from "msw";
import { DateTime } from "luxon";

import { DayAvailabilityQuery } from "@/app/search/restaurant-card/date-availabilty";
import { SearchSuggestionsQuery } from "@/components/searchbar";
import { Restaurant, SearchSuggestionKind, SuggestionGroup } from "@/graphql/graphql";
import { SlotAvailabilityQuery } from "@/app/search/restaurant-card/slot-availability";
import { RestaurantPreviewQuery } from "@/app/book/booking-form";
import { RestaurantSearchQuery } from "@/app/search/search-results";

import restaurantMockData from "./restaurant_mock_data.json";

export const handlers = [
    http.get("*/*", () => {
        return passthrough();
    }),
    graphql.query(RestaurantPreviewQuery, async ({ variables }) => {
        const restaurant = restaurantMockData.find((r) => r.id === variables.id) as Restaurant;

        return HttpResponse.json({
            data: {
                restaurant,
            },
        });
    }),

    graphql.query(RestaurantSearchQuery, async ({ variables }) => {
        const restaurants = restaurantMockData.filter((r) =>
            r.name.includes(variables.keyword ?? "")
        ) as Restaurant[];

        const pageSize = variables.first ?? 10;
        const after = variables.after;

        // Find start index based on cursor
        let startIndex = 0;

        if (after) {
            const cursorIndex = restaurants.findIndex((r) => r.id === after);

            startIndex = cursorIndex + 1;
        }

        // Get slice of restaurants for current page
        const endIndex = startIndex + pageSize;
        const pageRestaurants = restaurants.slice(startIndex, endIndex);

        // Determine if there are more pages
        const hasNextPage = endIndex < restaurants.length;

        return HttpResponse.json({
            data: {
                searchRestaurants: {
                    edges: pageRestaurants.map((r) => ({
                        node: r,
                        cursor: r.id,
                    })),
                    pageInfo: {
                        hasNextPage,
                        endCursor: pageRestaurants[pageRestaurants.length - 1]?.id,
                    },
                    totalCount: restaurants.length,
                },
            },
        });
    }),

    graphql.query(SearchSuggestionsQuery, async ({ query, variables }) => {
        return HttpResponse.json({
            data: {
                searchSuggestions: [
                    {
                        id: "b98d804f-50fe-470a-a6ea-3b496031ad9e",
                        label: "Random Sushi Restaurant",
                        value: "Random Sushi Restaurant",
                        kind: SearchSuggestionKind.Search,
                        group: SuggestionGroup.Restaurants,
                    },
                    {
                        id: "4758a32b-1f99-496c-8455-0eb221e42918",
                        label: "Ka's Coffee Shop",
                        value: "Ka's Coffee Shop",
                        kind: SearchSuggestionKind.Search,
                        group: SuggestionGroup.Restaurants,
                    },
                    {
                        id: "1e4add65-9c56-4c9b-8cee-68a46b871798",
                        label: "Jason's Bistro",
                        value: "Jason's Bistro",
                        kind: SearchSuggestionKind.Search,
                        group: SuggestionGroup.Restaurants,
                    },
                    {
                        id: "df8144dd-e22a-4aeb-916d-382b4ff7d3fa",
                        label: "The Coffee Bean & Tea Leaf",
                        value: "The Coffee Bean & Tea Leaf",
                        kind: SearchSuggestionKind.Search,
                        group: SuggestionGroup.Restaurants,
                    },

                    {
                        id: "japanese",
                        label: "Japanese",
                        value: "Japanese",
                        kind: SearchSuggestionKind.Select,
                        group: SuggestionGroup.Cuisines,
                    },
                    {
                        id: "indian",
                        label: "Indian",
                        value: "Indian",
                        kind: SearchSuggestionKind.Select,
                        group: SuggestionGroup.Cuisines,
                    },
                    {
                        id: "chinese",
                        label: "Chinese",
                        value: "Chinese",
                        kind: SearchSuggestionKind.Select,
                        group: SuggestionGroup.Cuisines,
                    },
                    {
                        id: "korean",
                        label: "Korean",
                        value: "Korean",
                        kind: SearchSuggestionKind.Select,
                        group: SuggestionGroup.Cuisines,
                    },
                    {
                        id: "thai",
                        label: "Thai",
                        value: "Thai",
                        kind: SearchSuggestionKind.Select,
                        group: SuggestionGroup.Cuisines,
                    },
                ],
            },
        });
    }),

    graphql.query(DayAvailabilityQuery, async ({ variables }) => {
        const today = DateTime.now().startOf("day");
        const defaultPageSize = 7;
        const pageSize = variables.first ?? defaultPageSize;

        // Calculate the start date: one day after the `after` cursor, or the `from` date
        const startDate = variables.after
            ? DateTime.fromISO(variables.after).startOf("day").plus({ days: 1 })
            : variables.from && variables.from !== "today"
              ? DateTime.fromISO(variables.from).startOf("day")
              : today;

        // Never go beyond two months from today
        const maxDate = today.plus({ months: 2 });

        // Build the list of AvailabilityEdges
        const edges: {
            cursor: string;
            node: { date: string; totalAvailableTableCount: number };
        }[] = [];
        let endDate: DateTime | undefined;

        for (let i = 0; i < pageSize; i++) {
            const current = startDate.plus({ days: i });

            if (current > maxDate) break;

            const tableCount = current.weekday === 6 || current.weekday === 7 ? 0 : 10;
            const dateStr = current.toISODate()!;

            edges.push({
                cursor: dateStr,
                node: {
                    date: dateStr,
                    totalAvailableTableCount: tableCount,
                },
            });
            endDate = current;
        }

        // Determine cursors and page flags
        const nextDay = startDate.plus({ days: edges.length });
        const hasNextPage = nextDay <= maxDate;
        const hasPreviousPage = Boolean(variables.after);
        const startCursor = edges[0]?.cursor ?? "";
        const endCursor = edges[edges.length - 1]?.cursor ?? "";

        return HttpResponse.json({
            data: {
                availabilities: {
                    edges,
                    pageInfo: {
                        hasNextPage,
                        endCursor,
                    },
                },
            },
        });
    }),

    graphql.query(SlotAvailabilityQuery, async ({ query, variables }) => {
        if (!variables.afterTime) {
            return HttpResponse.json({
                data: {
                    availabilities: { edges: [] },
                },
            });
        }

        const day = DateTime.fromISO(variables.date).startOf("day");
        const after = DateTime.fromISO(variables.afterTime);

        const timeSlots = [];

        const slotInterval = 15;

        const minutesInDay = 24 * 60;
        const slotCount = minutesInDay / slotInterval;

        for (let i = 0; i < slotCount; i++) {
            timeSlots.push({
                from: day.plus({ minutes: i * slotInterval }).toLocaleString(DateTime.TIME_SIMPLE),
                to: day
                    .plus({ minutes: (i + 1) * slotInterval })
                    .toLocaleString(DateTime.TIME_SIMPLE),
                availableTableCount: 10,
            });
        }

        const filteredTimeSlots = timeSlots
            .filter((slot) => {
                const slotFrom = DateTime.fromISO(slot.from);

                return slotFrom.hasSame(day, "day") && slotFrom >= after;
            })
            .slice(0, 5);

        return HttpResponse.json({
            data: {
                availabilities: {
                    edges: [
                        {
                            node: {
                                date: day.toISODate()!,
                                timeSlots: {
                                    edges: filteredTimeSlots.map((slot) => ({
                                        node: slot,
                                        cursor: slot.from,
                                    })),
                                },
                            },
                        },
                    ],
                },
            },
        });
    }),
];
