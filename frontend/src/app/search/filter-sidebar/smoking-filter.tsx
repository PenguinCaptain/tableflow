import { ChevronRight } from "lucide-react";
import { useEffect, useState } from "react";

import {
    SidebarGroup,
    SidebarGroupLabel,
    SidebarGroupContent,
    SidebarMenu,
    SidebarMenuItem,
    SidebarMenuButton,
} from "@/components/ui/sidebar";
import { Collapsible, CollapsibleTrigger, CollapsibleContent } from "@/components/ui/collapsible";
import { SmokingPreference } from "@/graphql/graphql";
import { Label } from "@/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { SearchContextType } from "@/app/search/search-layout";

export function SmokingFilter({ searchParam, setSearchParam }: SearchContextType) {
    const defaultValue = searchParam.smoking ?? SmokingPreference.Any;
    const [smoking, setSmoking] = useState<string>(defaultValue);

    useEffect(() => {
        if (smoking !== defaultValue) setSmoking(defaultValue);
    }, [searchParam.smoking]);

    useEffect(() => {
        setSearchParam({
            ...searchParam,
            smoking: smoking as SmokingPreference,
        });
    }, [smoking, setSearchParam]);

    return (
        <SidebarGroup className="py-0">
            <Collapsible className="group/collapsible" defaultOpen={true}>
                <SidebarGroupLabel
                    asChild
                    className="group/label text-sidebar-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground w-full text-sm">
                    <CollapsibleTrigger>
                        Smoking Preferences
                        <ChevronRight className="ml-auto transition-transform group-data-[state=open]/collapsible:rotate-90" />
                    </CollapsibleTrigger>
                </SidebarGroupLabel>
                <CollapsibleContent>
                    <SidebarGroupContent>
                        <SidebarMenu className="py-2">
                            <RadioGroup
                                className="justify-left flex w-full flex-col gap-2"
                                value={smoking}
                                onValueChange={setSmoking}>
                                <SidebarMenuItem className="h-8">
                                    <Label className="w-full" htmlFor="no-preference">
                                        <SidebarMenuButton asChild>
                                            <div className="flex items-center">
                                                <RadioGroupItem
                                                    id="no-preference"
                                                    value={SmokingPreference.Any}
                                                />
                                                <span className="pl-2">No Preference</span>
                                            </div>
                                        </SidebarMenuButton>
                                    </Label>
                                </SidebarMenuItem>
                                <SidebarMenuItem className="h-8">
                                    <Label className="w-full" htmlFor="no-smoking">
                                        <SidebarMenuButton asChild>
                                            <div className="flex items-center">
                                                <RadioGroupItem
                                                    id="no-smoking"
                                                    value={SmokingPreference.NonSmoking}
                                                />
                                                <span className="pl-2">No Smoking</span>
                                            </div>
                                        </SidebarMenuButton>
                                    </Label>
                                </SidebarMenuItem>
                                <SidebarMenuItem className="h-8">
                                    <Label className="w-full" htmlFor="smoking">
                                        <SidebarMenuButton asChild>
                                            <div className="flex items-center">
                                                <RadioGroupItem
                                                    id="smoking"
                                                    value={SmokingPreference.Smoking}
                                                />
                                                <span className="pl-2">Smoking Allowed</span>
                                            </div>
                                        </SidebarMenuButton>
                                    </Label>
                                </SidebarMenuItem>
                            </RadioGroup>
                            {/* <SidebarMenuItem>
                                <SidebarMenuButton>
                                    <div
                                        className="group/calendar-item border-sidebar-border text-sidebar-primary-foreground data-[active=true]:border-sidebar-primary data-[active=true]:bg-sidebar-primary flex aspect-square size-4 shrink-0 items-center justify-center rounded-sm border"
                                        data-active={index < 2}>
                                        <Check className="hidden size-3 group-data-[active=true]/calendar-item:block" />
                                    </div>
                                    {item.name}
                                </SidebarMenuButton>
                            </SidebarMenuItem> */}
                            {/* {data.calendars.map((item, index) => (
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
                                    ))} */}
                        </SidebarMenu>
                    </SidebarGroupContent>
                </CollapsibleContent>
            </Collapsible>
        </SidebarGroup>
    );
}
