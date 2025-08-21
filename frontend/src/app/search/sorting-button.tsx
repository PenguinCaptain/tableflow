"use client";

import { ArrowDownUp, MapPin, TrendingUp, Star } from "lucide-react";

import { useSearchContext } from "@/app/search/search-layout";
import { Button } from "@/components/ui/button";
import { SortBy, SortOrder } from "@/graphql/graphql";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from "@/components/ui/select";
import { Label } from "@/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { SearchParam, useSearch } from "@/lib/utils/search-util";

const sortByOptions = [
    { label: "Distance", icon: MapPin, sortBy: SortBy.Distance },
    { label: "Popularity", icon: TrendingUp, sortBy: SortBy.Popularity },
    { label: "Rating", icon: Star, sortBy: SortBy.Rating },
];

const sortOrderOptions = [
    { label: "Ascending", sortOrder: SortOrder.Asc },
    { label: "Descending", sortOrder: SortOrder.Desc },
];

const defaultSortOrderMap = {
    [SortBy.Distance]: SortOrder.Asc,
    [SortBy.Popularity]: SortOrder.Desc,
    [SortBy.Rating]: SortOrder.Desc,
};

const sortLabelMap = {
    [`${SortBy.Distance}-${SortOrder.Asc}`]: "Distance (closest)",
    [`${SortBy.Distance}-${SortOrder.Desc}`]: "Distance (farthest)",
    [`${SortBy.Popularity}-${SortOrder.Asc}`]: "Popularity (least popular)",
    [`${SortBy.Popularity}-${SortOrder.Desc}`]: "Popularity (most popular)",
    [`${SortBy.Rating}-${SortOrder.Asc}`]: "Rating (lowest)",
    [`${SortBy.Rating}-${SortOrder.Desc}`]: "Rating (highest)",
};

const getSortLabel = (sortBy: SortBy, sortOrder: SortOrder) => {
    return sortLabelMap[`${sortBy}-${sortOrder}`];
};

export function SortingButton() {
    const { searchParam: filter, setSearchParam: setFilter } = useSearchContext();
    const doSearch = useSearch();

    const handleSortByChange = (value: SortBy) => {
        applySorting({
            ...filter,
            sortBy: value,
            sortOrder: defaultSortOrderMap[value],
        });
    };
    const handleSortOrderChange = (value: SortOrder) => {
        applySorting({
            ...filter,
            sortOrder: value,
        });
    };

    const applySorting = (filter: SearchParam) => {
        setFilter(filter); // quick and dirty patch to avoid stale state
        doSearch(filter);
    };

    return (
        <Popover>
            <PopoverTrigger asChild>
                <Button variant="outline">
                    <ArrowDownUp className="h-4 w-4" />
                    {getSortLabel(filter.sortBy!, filter.sortOrder!)}
                </Button>
            </PopoverTrigger>
            <PopoverContent align="end" className="w-80 pb-6">
                <div className="grid gap-6">
                    <div className="space-y-2">
                        <h4 className="leading-none font-medium">Sort Orders</h4>
                        <p className="text-muted-foreground text-sm">
                            Set sorting order for your search.
                        </p>
                    </div>
                    <div className="grid gap-4">
                        <div className="grid items-center gap-3">
                            <Label htmlFor="sortBy">Sort By</Label>
                            <Select
                                value={filter.sortBy?.toString()}
                                onValueChange={handleSortByChange}>
                                <SelectTrigger>
                                    <SelectValue id="sortBy" placeholder="Select a sort order" />
                                </SelectTrigger>
                                <SelectContent>
                                    {sortByOptions.map((option) => (
                                        <SelectItem key={option.sortBy} value={option.sortBy}>
                                            <option.icon className="h-4 w-4" />
                                            {option.label}
                                        </SelectItem>
                                    ))}
                                </SelectContent>
                            </Select>
                        </div>
                        <div className="grid items-center gap-3">
                            <Label htmlFor="sortOrder">Sort Order</Label>
                            <RadioGroup
                                className="flex gap-4"
                                value={filter.sortOrder}
                                onValueChange={handleSortOrderChange}>
                                {sortOrderOptions.map((option) => (
                                    <div key={option.sortOrder} className="flex items-center gap-3">
                                        <RadioGroupItem
                                            id={`radio-${option.sortOrder}`}
                                            value={option.sortOrder}
                                        />
                                        <Label htmlFor={`radio-${option.sortOrder}`}>
                                            {option.label}
                                        </Label>
                                    </div>
                                ))}
                            </RadioGroup>
                        </div>
                        {/* <div className="grid grid-cols-3 items-center gap-4">
                            <Label htmlFor="maxWidth">Max. width</Label>
                            <Input id="maxWidth" defaultValue="300px" className="col-span-2 h-8" />
                        </div>
                        <div className="grid grid-cols-3 items-center gap-4">
                            <Label htmlFor="height">Height</Label>
                            <Input id="height" defaultValue="25px" className="col-span-2 h-8" />
                        </div>
                        <div className="grid grid-cols-3 items-center gap-4">
                            <Label htmlFor="maxHeight">Max. height</Label>
                            <Input id="maxHeight" defaultValue="none" className="col-span-2 h-8" />
                        </div> */}
                    </div>
                </div>
            </PopoverContent>
        </Popover>
    );
}
