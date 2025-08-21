import SearchLayout from "@/app/search/search-layout";
import { SearchResults } from "@/app/search/search-results";
import { parseSearchParams } from "@/lib/utils/search-util";

export default async function Page({ searchParams }: { searchParams: Promise<string> }) {
    const params = await searchParams;

    console.log("params", params);
    const searchParam = parseSearchParams(params);

    return (
        <SearchLayout defaultSearchParam={searchParam}>
            <SearchResults applyingSearchParam={searchParam} />
        </SearchLayout>
    );
}
