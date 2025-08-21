import React, { useEffect } from "react";
import { v5 as uuidv5 } from "uuid";

import { Button } from "@/components/ui/button";
import { graphql } from "@/graphql";
import { useGraphQL } from "@/lib/use-graphql";
import { RestaurantFilterInput, SearchSuggestion, SearchSuggestionKind } from "@/graphql/graphql";
import { useSearch } from "@/lib/utils/search-util";
import { SearchInput, SuggestionItem, SuggestionItemGroup } from "@/components/searchinput";

import { DateTimePicker, DateTimeValue } from "./datetime-picker";
import { PartyPicker } from "./party-picker";

export const SearchSuggestionsQuery = graphql(`
    query SearchSuggestions($keyword: String, $filter: RestaurantFilterInput) {
        searchSuggestions(keyword: $keyword, filter: $filter) {
            label
            value
            kind
            group
        }
    }
`);

const GROUPS: SuggestionItemGroup[] = [
    {
        id: "RESTAURANTS",
        label: "Restaurants",
    },
    {
        id: "CUISINES",
        label: "Cuisines",
        singleSelect: true,
    },
    {
        id: "AREAS",
        label: "Areas",
        singleSelect: true,
    },
    {
        id: "RECENT_SEARCHES",
        label: "Recent Searches",
    },
];

type SearchBarProps = {
    filter: RestaurantFilterInput;
    setFilter: (filter: RestaurantFilterInput) => void;
};

const getSuggestionId = (suggestion: SearchSuggestion) => {
    const payload = [suggestion.value, suggestion.group, suggestion.kind].join(".");

    return uuidv5(payload, uuidv5.URL);
};

export function SearchBar({ filter, setFilter }: SearchBarProps) {
    const defaultDateTime = filter.dateTime as string | undefined;
    const [partySize, setPartySize] = React.useState<number>(filter.partySize ?? 1);
    const [dateTime, setDateTime] = React.useState<DateTimeValue>(defaultDateTime);
    const [search, setSearch] = React.useState("");
    const doSearch = useSearch();

    const { data, isLoading } = useGraphQL(SearchSuggestionsQuery, {
        keyword: search,
        input: filter,
    });

    const items: SuggestionItem[] =
        data?.searchSuggestions?.map((suggestion: SearchSuggestion) => ({
            id: getSuggestionId(suggestion), //this must be deterministic & globally unique
            label: suggestion.label,
            value: suggestion.value,
            type: suggestion.kind === SearchSuggestionKind.Search ? "search" : "select",
            group: GROUPS.find((group) => group.id === suggestion.group),
        })) ?? [];

    const getDefaultSelection = () => {
        const selected = [];

        if (filter.cuisines) {
            filter.cuisines.forEach((cuisine) => {
                const item = items.find((item) => item.value === cuisine);

                if (item) {
                    selected.push(item.id);
                }
            });
        }
        if (filter.area) {
            const item = items.find((item) => item.value === filter.area);

            if (item) {
                selected.push(item.id);
            }
        }

        return selected;
    };

    const [selected, setSelected] = React.useState<string[]>(getDefaultSelection());

    const itemMap = items.reduce(
        (acc, item) => {
            acc[item.id] = item;

            return acc;
        },
        {} as Record<string, SuggestionItem>
    );

    const filterItems = (itemIds: string[], groupId: string) => {
        return itemIds
            .filter((id) => {
                const item = itemMap[id];

                return item && item.group?.id === groupId;
            })
            .map((id) => itemMap[id]);
    };

    useEffect(() => {
        setFilter({
            ...filter,
            cuisines: filterItems(selected, "CUISINES").map((item) => item.value),
            area: filterItems(selected, "AREAS")[0]?.value,
        });
    }, [selected]);

    useEffect(() => {
        setFilter({
            ...filter,
            dateTime: dateTime,
            partySize: partySize,
        });
    }, [dateTime, partySize]);

    const handleSearch = () => {
        doSearch({
            keyword: search || undefined,
            ...filter,
        });
    };

    return (
        <div className="flex flex-row gap-4">
            <SearchInput
                className="min-w-0 flex-1"
                isLoading={isLoading}
                items={items}
                searchValue={search}
                selectedValue={selected}
                onExecute={handleSearch}
                onSearchValueChange={setSearch}
                onSelectedValueChange={setSelected}
            />
            {/* <Input
                placeholder="Search for a restaurant"
                startIcon={SearchIcon}
                type="text"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
            /> */}
            <DateTimePicker className="shrink-0" dateTime={dateTime} onChangeAction={setDateTime} />
            <PartyPicker className="shrink-0" partySize={partySize} setPartySize={setPartySize} />
            <Button onClick={handleSearch}>Search</Button>
        </div>
    );
}
