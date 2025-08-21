"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { DateTime } from "luxon";
import { EmblaCarouselType } from "embla-carousel";
import { Loader2 } from "lucide-react";

import { graphql } from "@/graphql";
import { useInfiniteGraphQLQuery as useInfiniteGraphQL } from "@/lib/use-graphql";
import { Carousel, CarouselApi, CarouselContent, CarouselItem } from "@/components/ui/carousel";
import { cn } from "@/lib/utils";
import { Skeleton } from "@/components/ui/skeleton";
import { Separator } from "@/components/ui/separator";

export const DayAvailabilityQuery = graphql(`
    query DayAvailability($restaurantId: ID!, $from: Date, $first: Int, $after: String) {
        availabilities(restaurantId: $restaurantId, from: $from, first: $first, after: $after) {
            edges {
                node {
                    date
                    totalAvailableTableCount
                }
            }
            pageInfo {
                hasNextPage
                endCursor
            }
        }
    }
`);

function useAvailabilityInfiniteQuery(restaurantId: string) {
    const today = DateTime.now().toISODate();
    const pageSize = 7;

    const { data, fetchNextPage, hasNextPage, isFetchingNextPage, isFetching } = useInfiniteGraphQL(
        DayAvailabilityQuery,
        ({ pageParam }) => ({
            restaurantId: restaurantId,
            from: today,
            first: pageSize,
            after: pageParam,
        }),
        {
            getNextPageParam: (lastPage) =>
                lastPage.availabilities.pageInfo.hasNextPage
                    ? lastPage.availabilities.pageInfo.endCursor
                    : undefined,
            initialPageParam: null as string | null,
        }
    );

    return { data, fetchNextPage, hasNextPage, isFetchingNextPage, isFetching };
}

export function DateAvailability({ restaurantId }: { restaurantId: string }) {
    const { data, fetchNextPage, hasNextPage, isFetchingNextPage, isFetching } =
        useAvailabilityInfiniteQuery(restaurantId);

    const isFetchingRef = useRef(false);

    const hasNextPageRef = useRef(false);
    const isFetchingNextPageRef = useRef(false);

    useEffect(() => {
        hasNextPageRef.current = hasNextPage;
        isFetchingNextPageRef.current = isFetchingNextPage;
    }, [hasNextPage, isFetchingNextPage]);

    const allDays = data?.pages.flatMap((v) => v.availabilities.edges.map((e) => e.node)) ?? [];

    const [api, setApi] = useState<CarouselApi | null>(null);

    const onScroll = useCallback(
        (emblaApi: EmblaCarouselType) => {
            const lastIndex = emblaApi.slideNodes().length - 1;
            const lastInView = emblaApi.slidesInView().includes(lastIndex);

            const engine = emblaApi.internalEngine();

            if (lastInView && hasNextPageRef.current && !isFetchingRef.current) {
                if (engine.dragHandler.pointerDown()) return;

                isFetchingRef.current = true;
                fetchNextPage().finally(() => {
                    isFetchingRef.current = false;
                });
            }
        },
        [fetchNextPage, hasNextPage, isFetchingNextPage]
    );

    useEffect(() => {
        if (!api) return;
        api.on("scroll", () => onScroll(api));

        const onResize = () => api.reInit();

        window.addEventListener("resize", onResize);

        api.on("destroy", () => {
            window.removeEventListener("resize", onResize);
        });
    }, [api, onScroll]);

    useEffect(() => {
        if (!api) return;
        api.reInit();
    }, [api, allDays]);

    const getWeekdayColor = (weekday: number) => {
        // Luxon weekday: Monday = 1, Sunday = 7
        if (weekday === 7) return "text-red-400 font-bold"; // Sunday
        if (weekday === 6) return "text-blue-400 font-bold"; // Saturday

        return "text-primary";
    };

    if (!data && isFetching) {
        return (
            <div className="flex h-24 w-full items-center justify-center rounded-md">
                <Skeleton className="h-full w-full" />
            </div>
        );
    }

    // className="basis-1/3 sm:basis-1/4 md:basis-1/5 lg:basis-1/6 xl:basis-1/7"

    return (
        <Carousel
            className="w-full rounded-md border select-none"
            opts={{
                containScroll: "trimSnaps",
                skipSnaps: true,
                slidesToScroll: 7,
            }}
            setApi={setApi}>
            <CarouselContent className="m-0">
                {allDays.map((day) => {
                    const dt = DateTime.fromISO(day.date);
                    const weekday = dt.weekday;
                    const isZero = Number(day.totalAvailableTableCount) === 0;

                    return (
                        <CarouselItem
                            key={day.date}
                            className="basis-1/7 border-r p-0 first:border-l">
                            <div className="flex h-24 flex-col items-center justify-between">
                                <div className="flex h-2/7 w-full max-w-0 items-center justify-center">
                                    <span
                                        className={cn(
                                            "text-xs font-medium",
                                            getWeekdayColor(weekday)
                                        )}>
                                        {dt.toFormat("ccc")}
                                    </span>
                                </div>
                                <Separator />

                                <button
                                    className={cn(
                                        "flex h-5/7 w-full items-center justify-center",
                                        !isZero && "hover:bg-muted cursor-pointer",
                                        isZero && "cursor-not-allowed"
                                    )}>
                                    <div className="flex h-full w-full max-w-0 flex-col items-center justify-center gap-3">
                                        <div className="text-xs">{dt.toFormat("M/d")}</div>
                                        <div>
                                            {isZero ? (
                                                <div className="relative inline-block h-4 w-4">
                                                    <div className="border-muted-foreground absolute top-1/2 left-1/2 w-2/3 -translate-x-1/2 -translate-y-1/2 border-2 border-b-0" />
                                                </div>
                                            ) : (
                                                <div
                                                    className={cn(
                                                        "inline-block h-4 w-4 rounded-full border-2 border-green-400"
                                                    )}
                                                />
                                            )}
                                        </div>
                                    </div>
                                </button>
                            </div>
                        </CarouselItem>
                    );
                })}

                {hasNextPage && (
                    <CarouselItem className="basis-1/7 p-0">
                        <div className="flex h-full items-center justify-center">
                            <Loader2 className="text-muted-foreground animate-spin" />
                        </div>
                    </CarouselItem>
                )}
            </CarouselContent>
        </Carousel>
    );
}
