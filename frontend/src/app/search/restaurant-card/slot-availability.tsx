"use client";

import { DateTime } from "luxon";
import { CalendarIcon, Loader2, UserIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { graphql } from "@/graphql";
import { useGraphQL } from "@/lib/use-graphql";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

export const SlotAvailabilityQuery = graphql(`
    query SlotAvailability(
        $restaurantId: ID!
        $date: Date!
        $afterTime: Time!
        $firstSlots: Int! = 7
        $partySize: Int!
    ) {
        availabilities(restaurantId: $restaurantId, from: $date, first: 1) {
            edges {
                node {
                    date
                    timeSlots(
                        timeAfter: $afterTime # only slots that begin later than this
                        first: $firstSlots # cap the window at 5
                        minAvailable: $partySize # hide slots that are already full
                    ) {
                        edges {
                            node {
                                from
                                to
                                availableTableCount
                            }
                        }
                    }
                }
            }
        }
    }
`);

export function SlotAvailability({
    restaurantId,
    dateTime,
    partySize,
}: {
    restaurantId: string;
    dateTime: string;
    partySize: number;
}) {
    const dateTimeObj = DateTime.fromISO(dateTime);
    const { data, isLoading } = useGraphQL(SlotAvailabilityQuery, {
        restaurantId,
        date: dateTimeObj.toISODate()!,
        afterTime: dateTimeObj.toLocaleString(DateTime.TIME_SIMPLE),
        partySize,
    });

    return (
        <Card className="w-full gap-4">
            <CardHeader>
                <CardTitle className="flex flex-row items-center gap-2 font-normal">
                    <CalendarIcon className="h-4 w-4" />
                    {dateTimeObj.toLocaleString(DateTime.DATETIME_SHORT)}
                    <UserIcon className="h-4 w-4" />
                    {partySize >= 11 ? "10+" : partySize}
                </CardTitle>
            </CardHeader>
            <CardContent>
                {isLoading ? (
                    <div className="flex h-full w-full items-center justify-center">
                        <div className="flex h-9 w-9 items-center justify-center">
                            <Loader2 className="h-full animate-spin" />
                        </div>
                    </div>
                ) : data && data.availabilities.edges[0].node.timeSlots.edges.length > 0 ? (
                    <div className="flex gap-2">
                        {data?.availabilities.edges[0].node.timeSlots.edges.map((slot) => (
                            <Button key={slot.node.from} variant="secondary">
                                {DateTime.fromISO(slot.node.from).toLocaleString(
                                    DateTime.TIME_SIMPLE
                                )}
                            </Button>
                        ))}
                    </div>
                ) : (
                    <div className="flex h-full w-full items-center justify-center">
                        <p className="text-muted-foreground h-9 px-4 py-2 text-sm">
                            No availability
                        </p>
                    </div>
                )}
            </CardContent>
        </Card>
    );
}
