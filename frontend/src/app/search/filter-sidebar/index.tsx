import * as React from "react";
import { SlidersHorizontal } from "lucide-react";

import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarSeparator,
} from "@/components/ui/sidebar";
import { BudgetFilter } from "@/app/search/filter-sidebar/budget-filter";
import { ReservationFilter } from "@/app/search/filter-sidebar/reservation-filter";
import { SmokingFilter } from "@/app/search/filter-sidebar/smoking-filter";
import { ServicesFilter, SpecialPreferenceFilter } from "@/app/search/filter-sidebar/detail-filter";
import { Button } from "@/components/ui/button";
import { SearchParam, useSearch } from "@/lib/utils/search-util";
import { SearchContextType } from "@/app/search/search-layout";

const defaultSearchParam: SearchParam = {
    keyword: undefined,
    area: undefined,
    cuisines: undefined,
    dateTime: undefined,
    maxBudget: undefined,
    mealType: undefined,
    minBudget: undefined,
    near: undefined,
    partySize: undefined,
    paymentMethods: undefined,
    radiusMetres: undefined,
    services: undefined,
    smoking: undefined,
    sortBy: undefined,
    sortOrder: undefined,
    specialPreferences: undefined,
};

export function FilterSidebar({
    searchParam,
    setSearchParam,
    ...props
}: React.ComponentProps<typeof Sidebar> & SearchContextType) {
    const doSearch = useSearch();

    const applyFilters = () => {
        doSearch(searchParam);
    };

    const resetFilters = () => {
        setSearchParam(defaultSearchParam);
        doSearch(defaultSearchParam);
    };

    return (
        <Sidebar {...props}>
            <SidebarHeader className="border-sidebar-border mt-[-1px] h-14 border-b">
                <div className="text-sidebar-primary-foreground text-md flex items-center gap-2 p-2 font-bold">
                    <SlidersHorizontal className="size-4" />
                    <span>Search Filters</span>
                </div>
            </SidebarHeader>
            <SidebarContent>
                <div />
                <ReservationFilter searchParam={searchParam} setSearchParam={setSearchParam} />
                <SidebarSeparator className="mx-0" />
                <BudgetFilter searchParam={searchParam} setSearchParam={setSearchParam} />
                <SidebarSeparator className="mx-0" />
                <SmokingFilter searchParam={searchParam} setSearchParam={setSearchParam} />
                <SidebarSeparator className="mx-0" />
                <SpecialPreferenceFilter
                    searchParam={searchParam}
                    setSearchParam={setSearchParam}
                />
                <SidebarSeparator className="mx-0" />
                <ServicesFilter searchParam={searchParam} setSearchParam={setSearchParam} />
            </SidebarContent>
            <SidebarFooter>
                <SidebarMenu className="gap-2">
                    <SidebarMenuItem>
                        <SidebarMenuButton asChild>
                            <Button variant="secondary" onClick={resetFilters}>
                                Reset Filters
                            </Button>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                    <SidebarMenuItem>
                        <SidebarMenuButton asChild>
                            <Button variant="default" onClick={applyFilters}>
                                Apply Filters
                            </Button>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                </SidebarMenu>
            </SidebarFooter>
        </Sidebar>
    );
}
