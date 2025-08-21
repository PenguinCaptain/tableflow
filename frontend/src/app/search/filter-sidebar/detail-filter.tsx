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
import { ServiceOption, SpecialPreference } from "@/graphql/graphql";
import { Label } from "@/components/ui/label";
import { Checkbox } from "@/components/ui/checkbox";
import { SearchContextType } from "@/app/search/search-layout";
import { shallowArrayEqual } from "@/lib/utils/array-util";

type EnumType = { [key: string]: string };

export type DetailFilterProps<T extends EnumType, V extends T[keyof T]> = {
    label: string;
    fieldLabels: Record<V, string>;
    enumObj: T;
    value: V[];
    setValue: (value: V[]) => void;
};

function getEnumValueKeyPairs<T extends EnumType>(enumObj: T) {
    return Object.entries(enumObj).map(([k, v]) => ({
        key: v,
        value: k,
    })) as { key: T[keyof T]; value: keyof T }[];
}

function getEnumKeys<T extends EnumType>(enumObj: T) {
    return Object.keys(enumObj) as (keyof T)[];
}

function getEnumValues<T extends EnumType>(enumObj: T) {
    return Object.values(enumObj) as T[keyof T][];
}

export function DetailFilter<T extends EnumType, V extends T[keyof T]>({
    label,
    fieldLabels,
    enumObj,
    value,
    setValue,
}: DetailFilterProps<T, V>) {
    const options = getEnumValues(enumObj);

    return (
        <SidebarGroup className="py-0">
            <Collapsible className="group/collapsible" defaultOpen={true}>
                <SidebarGroupLabel
                    asChild
                    className="group/label text-sidebar-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground w-full text-sm">
                    <CollapsibleTrigger>
                        {label}
                        <ChevronRight className="ml-auto transition-transform group-data-[state=open]/collapsible:rotate-90" />
                    </CollapsibleTrigger>
                </SidebarGroupLabel>
                <CollapsibleContent>
                    <SidebarGroupContent>
                        <SidebarMenu className="py-2">
                            <div className="justify-left flex w-full flex-col gap-2">
                                {options.map((option) => (
                                    <SidebarMenuItem key={option} className="h-8">
                                        <Label className="w-full" htmlFor={option}>
                                            <SidebarMenuButton asChild>
                                                <div className="flex items-center">
                                                    <Checkbox
                                                        checked={value.includes(option as V)}
                                                        id={option}
                                                        value={option}
                                                        onCheckedChange={(checked) => {
                                                            if (checked) {
                                                                setValue([...value, option as V]);
                                                            } else {
                                                                setValue(
                                                                    value.filter(
                                                                        (v) => v !== option
                                                                    )
                                                                );
                                                            }
                                                        }}
                                                    />
                                                    <span className="pl-2">
                                                        {fieldLabels[option as V]}
                                                    </span>
                                                </div>
                                            </SidebarMenuButton>
                                        </Label>
                                    </SidebarMenuItem>
                                ))}
                                {/* <SidebarMenuItem className="h-8">
                                    <Label className="w-full" htmlFor="no-preference">
                                        <SidebarMenuButton asChild>
                                            <div className="flex items-center">
                                                <Checkbox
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
                                </SidebarMenuItem> */}
                            </div>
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

export function SpecialPreferenceFilter({ searchParam, setSearchParam }: SearchContextType) {
    const defaultValue = searchParam.specialPreferences || [];
    const [value, setValue] = useState<SpecialPreference[]>(defaultValue);

    const fieldLabels: Record<SpecialPreference, string> = {
        [SpecialPreference.AllYouCanDrink]: "All You Can Drink",
        [SpecialPreference.AllYouCanEat]: "All You Can Eat",
    };

    useEffect(() => {
        if (!shallowArrayEqual(value, defaultValue)) setValue(defaultValue);
    }, [searchParam.specialPreferences]);

    useEffect(() => {
        setSearchParam({
            ...searchParam,
            specialPreferences: value,
        });
    }, [value, setSearchParam]);

    return (
        <DetailFilter
            enumObj={SpecialPreference}
            fieldLabels={fieldLabels}
            label="Special Preferences"
            setValue={setValue}
            value={value}
        />
    );
}

export function ServicesFilter({ searchParam, setSearchParam }: SearchContextType) {
    const defaultValue = searchParam.services || [];
    const [value, setValue] = useState<ServiceOption[]>(defaultValue);

    const fieldLabels: Record<ServiceOption, string> = {
        [ServiceOption.DineIn]: "Dine In",
        [ServiceOption.Delivery]: "Delivery",
        [ServiceOption.Takeout]: "Takeout",
    };

    useEffect(() => {
        if (!shallowArrayEqual(value, defaultValue)) setValue(defaultValue);
    }, [searchParam.services]);

    useEffect(() => {
        setSearchParam({
            ...searchParam,
            services: value,
        });
    }, [value, setSearchParam]);

    return (
        <DetailFilter
            enumObj={ServiceOption}
            fieldLabels={fieldLabels}
            label="Takeout/Delivey Services"
            setValue={setValue}
            value={value}
        />
    );
}
