"use client";

import { Fragment } from "react";
import { Loader2 } from "lucide-react";

import { RestaurantCard } from "@/app/search/restaurant-card/restaurant-card";
import { RestaurantFilterInput } from "@/graphql/graphql";
import { SortingButton } from "@/app/search/sorting-button";
import { graphql } from "@/graphql";
import { useInfiniteGraphQLQuery } from "@/lib/use-graphql";
import { SearchParam } from "@/lib/utils/search-util";
import InfiniteScroll from "@/components/infinite-scroll";

export const RestaurantSearchQuery = graphql(/* GraphQL */ `
    query RestaurantSearch(
        $keyword: String
        $filter: RestaurantFilterInput!
        $first: Int
        $after: String
    ) {
        searchRestaurants(keyword: $keyword, filter: $filter, first: $first, after: $after) {
            edges {
                node {
                    id
                    ...RestaurantCardData
                }
            }
            pageInfo {
                endCursor
                hasNextPage
            }
            totalCount
        }
    }
`);

const toFilter = (searchParam: SearchParam) => {
    return {
        ...(searchParam as RestaurantFilterInput),
        keyword: undefined, //ugly but works
    };
};

function useRestaurantSearch(searchParam: SearchParam) {
    const pageSize = 10;

    return useInfiniteGraphQLQuery(
        RestaurantSearchQuery,
        ({ pageParam }) => ({
            filter: toFilter(searchParam),
            keyword: searchParam.keyword,
            first: pageSize,
            after: pageParam,
        }),
        {
            getNextPageParam: (lastPage) =>
                lastPage.searchRestaurants.pageInfo.hasNextPage
                    ? lastPage.searchRestaurants.pageInfo.endCursor
                    : undefined,
            initialPageParam: undefined as string | undefined,
        }
    );
}

export function SearchResults({ applyingSearchParam }: { applyingSearchParam: SearchParam }) {
    console.log("applyingSearchParam", applyingSearchParam);
    const { data, fetchNextPage, hasNextPage, isFetchingNextPage } =
        useRestaurantSearch(applyingSearchParam);

    const totalCount = data?.pages[0]?.searchRestaurants.totalCount ?? 0;

    const restaurants = data?.pages.flatMap((page) =>
        page.searchRestaurants.edges.map((edge) => edge.node)
    );

    return (
        <Fragment>
            <header className="bg-background flex h-14 shrink-0 items-center justify-between gap-2 border-b px-4">
                <span className="text-md font-bold">{totalCount} restaurants found</span>
                <SortingButton />
            </header>
            <div className="flex flex-1 flex-col items-center gap-4 p-4">
                {/* <div className="grid auto-rows-min gap-4 md:grid-cols-5">
                        {Array.from({ length: 20 }).map((_, i) => (
                            <div key={i} className="aspect-square rounded-xl bg-muted/50" />
                        ))}
                    </div> */}
                {restaurants?.map((restaurant) => (
                    <RestaurantCard
                        key={restaurant.id}
                        applyingSearchParam={applyingSearchParam}
                        restaurant={restaurant}
                    />
                ))}
                <InfiniteScroll
                    hasMore={hasNextPage}
                    isLoading={isFetchingNextPage}
                    next={fetchNextPage}
                    threshold={1}>
                    {hasNextPage && <Loader2 className="my-4 h-8 w-8 animate-spin" />}
                </InfiniteScroll>
            </div>
        </Fragment>
    );
}
