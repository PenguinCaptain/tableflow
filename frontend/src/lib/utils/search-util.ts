import { redirect, RedirectType } from "next/navigation";

import { RestaurantFilterInput } from "@/graphql/graphql";
import { RestaurantFilterInputSchema } from "@/graphql/validation";
import { parseQuery, stringifyQuery } from "@/lib/utils/query-util";

export type SearchParam = RestaurantFilterInput & { keyword?: string };

export function parseSearchParams(params: string): SearchParam {
    return parseQuery<RestaurantFilterInput, ReturnType<typeof RestaurantFilterInputSchema>>(
        params,
        RestaurantFilterInputSchema()
    ) as SearchParam;
}

export function useSearch() {
    const doSearch = (params: SearchParam) => {
        const query = stringifyQuery(params);

        redirect(`/search?${query}`, RedirectType.push);
    };

    return doSearch;
}
