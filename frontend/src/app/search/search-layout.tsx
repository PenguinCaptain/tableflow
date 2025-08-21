"use client";

import { createContext, useContext, useState } from "react";

import { FilterSidebar } from "@/app/search/filter-sidebar";
import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar";
import { SearchParam } from "@/lib/utils/search-util";
import { useOnTop } from "@/lib/utils/scroll-util";

export type SearchContextType = {
    searchParam: SearchParam;
    setSearchParam: (searchParam: SearchParam) => void;
};

const SearchContext = createContext<SearchContextType | null>(null);

export function useSearchContext() {
    const context = useContext(SearchContext);

    if (!context) {
        throw new Error("useSearchContext must be used within a SearchLayout");
    }

    return context;
}

export default function SearchLayout({
    children,
    defaultSearchParam,
}: {
    children: React.ReactNode;
    defaultSearchParam: SearchParam;
}) {
    const [searchParam, setSearchParam] = useState<SearchParam>(defaultSearchParam);

    const isOnTop = useOnTop();

    return (
        <SearchContext.Provider value={{ searchParam, setSearchParam }}>
            <SidebarProvider
                style={
                    {
                        "--sidebar-width": "18rem",
                        "--sidebar-width-mobile": "20rem",
                    } as React.CSSProperties
                }>
                <FilterSidebar
                    className={`bg-card ${isOnTop ? "relative" : "fixed"} top-[var(--ui-header-height)+1rem] z-50 h-[calc(100vh-var(--ui-header-height)-var(--ui-footer-height)-2rem)] rounded-xl border`}
                    collapsible="none"
                    searchParam={searchParam}
                    setSearchParam={setSearchParam}
                />

                <SidebarInset className="ml-auto max-w-[calc(100%-var(--sidebar-width))]">
                    {children}
                </SidebarInset>
            </SidebarProvider>
        </SearchContext.Provider>
    );
}
