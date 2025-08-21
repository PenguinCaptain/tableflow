import { ChevronRight } from "lucide-react";
import { useEffect, useState } from "react";

import {
    SidebarGroup,
    SidebarGroupLabel,
    SidebarGroupContent,
    SidebarMenu,
    SidebarMenuItem,
} from "@/components/ui/sidebar";
import { Collapsible, CollapsibleTrigger, CollapsibleContent } from "@/components/ui/collapsible";
import { DateTimePicker, DateTimeValue } from "@/components/datetime-picker";
import { PartyPicker } from "@/components/party-picker";
import { SearchContextType } from "@/app/search/search-layout";

export function ReservationFilter({ searchParam, setSearchParam }: SearchContextType) {
    const defaultValue = searchParam.dateTime ?? undefined;
    const defaultPartySize = (searchParam.partySize as number | undefined) ?? 1;
    const [dateTime, setDateTime] = useState<DateTimeValue>(defaultValue);
    const [partySize, setPartySize] = useState<number>(defaultPartySize);

    useEffect(() => {
        if (dateTime !== defaultValue) setDateTime(defaultValue);
    }, [searchParam.dateTime]);

    useEffect(() => {
        if (partySize !== defaultPartySize) setPartySize(defaultPartySize);
    }, [searchParam.partySize]);

    useEffect(() => {
        setSearchParam({
            ...searchParam,
            dateTime: dateTime,
            partySize: partySize,
        });
    }, [dateTime, partySize, setSearchParam]);

    return (
        <SidebarGroup className="py-0">
            <Collapsible className="group/collapsible" defaultOpen={true}>
                <SidebarGroupLabel
                    asChild
                    className="group/label text-sidebar-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground w-full text-sm">
                    <CollapsibleTrigger>
                        Reservation
                        <ChevronRight className="ml-auto transition-transform group-data-[state=open]/collapsible:rotate-90" />
                    </CollapsibleTrigger>
                </SidebarGroupLabel>
                <CollapsibleContent>
                    <SidebarGroupContent>
                        <SidebarMenu className="flex min-h-8 w-full flex-col items-center justify-center gap-2 p-2">
                            <SidebarMenuItem className="flex min-h-8 w-full flex-col gap-2 py-2">
                                Arrive By
                                <DateTimePicker
                                    className="w-full flex-col"
                                    dateTime={dateTime}
                                    onChangeAction={setDateTime}
                                />
                            </SidebarMenuItem>
                            <SidebarMenuItem className="flex min-h-8 w-full flex-col gap-2 py-2">
                                Party Size
                                <PartyPicker
                                    className="w-full"
                                    partySize={partySize}
                                    setPartySize={setPartySize}
                                />
                            </SidebarMenuItem>
                        </SidebarMenu>
                        {/* <SidebarMenu>
                            {data.calendars.map((item, index) => (
                                <SidebarMenuItem key={item.name}>
                                    <SidebarMenuButton>
                                        <div
                                            className="group/calendar-item border-sidebar-border text-sidebar-primary-foreground data-[active=true]:border-sidebar-primary data-[active=true]:bg-sidebar-primary flex aspect-square size-4 shrink-0 items-center justify-center rounded-sm border"
                                            data-active={index < 2}>
                                            <Check className="hidden size-3 group-data-[active=true]/calendar-item:block" />
                                        </div>
                                        {item.name}
                                    </SidebarMenuButton>
                                </SidebarMenuItem>
                            ))}
                        </SidebarMenu> */}
                    </SidebarGroupContent>
                </CollapsibleContent>
            </Collapsible>
        </SidebarGroup>
    );
}
