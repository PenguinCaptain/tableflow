import { ChevronRight, MoonIcon, SunIcon } from "lucide-react";
import { useEffect, useState } from "react";

import { Collapsible, CollapsibleTrigger, CollapsibleContent } from "@/components/ui/collapsible";
import {
    SidebarGroup,
    SidebarMenu,
    SidebarGroupContent,
    SidebarMenuItem,
    SidebarGroupLabel,
} from "@/components/ui/sidebar";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { Label } from "@/components/ui/label";
import { PriceSlider } from "@/app/search/filter-sidebar/price-slider";
import { MealType } from "@/graphql/graphql";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { SearchContextType } from "@/app/search/search-layout";
import { shallowArrayEqual } from "@/lib/utils/array-util";

export function BudgetFilter({ searchParam, setSearchParam }: SearchContextType) {
    const defaultMinBudget = searchParam.minBudget ?? 0;
    const defaultMaxBudget = searchParam.maxBudget ?? 150;
    const [range, setRange] = useState<number[]>([defaultMinBudget, defaultMaxBudget]);

    const defaultMealType = searchParam.mealType ?? "";
    const [mealType, setMealType] = useState<string>(defaultMealType);

    useEffect(() => {
        if (mealType !== defaultMealType) setMealType(defaultMealType);
    }, [searchParam.mealType]);

    useEffect(() => {
        if (!shallowArrayEqual(range, [defaultMinBudget, defaultMaxBudget]))
            setRange([defaultMinBudget, defaultMaxBudget]);
    }, [searchParam.minBudget, searchParam.maxBudget]);

    useEffect(() => {
        setSearchParam({
            ...searchParam,
            mealType: mealType ? (mealType as MealType) : MealType.Lunch,
            minBudget: Math.min(...range),
            maxBudget: Math.max(...range),
        });
    }, [range, setSearchParam]);

    useEffect(() => {
        setSearchParam({
            ...searchParam,
            mealType: mealType ? (mealType as MealType) : undefined,
        });
    }, [mealType, setSearchParam]);

    return (
        <SidebarGroup className="py-0">
            <Collapsible className="group/collapsible" defaultOpen={true}>
                <SidebarGroupLabel
                    asChild
                    className="group/label text-sidebar-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground w-full text-sm">
                    <CollapsibleTrigger>
                        Budget
                        <ChevronRight className="ml-auto transition-transform group-data-[state=open]/collapsible:rotate-90" />
                    </CollapsibleTrigger>
                </SidebarGroupLabel>
                <CollapsibleContent>
                    <SidebarGroupContent>
                        <SidebarMenu className="flex min-h-8 w-full flex-col items-center justify-center gap-2 p-2">
                            <SidebarMenuItem className="flex min-h-8 w-full flex-col gap-2 py-2">
                                <span className="text-sidebar-primary-foreground w-full text-left text-sm">
                                    Budget Per Person{" "}
                                    <span className="text-muted-foreground text-xs">
                                        (S$ 0 - S$ 150)
                                    </span>
                                </span>
                                <PriceSlider
                                    className="my-2"
                                    max={150}
                                    min={0}
                                    step={5}
                                    value={range}
                                    onValueChange={setRange}
                                />
                            </SidebarMenuItem>
                            <SidebarMenuItem className="flex min-h-8 w-full flex-col gap-2 py-2">
                                <span className="text-sidebar-primary-foreground w-full text-left text-sm">
                                    Meal Type
                                </span>
                                <RadioGroup
                                    className="justify-left flex w-full flex-row gap-6"
                                    value={mealType}
                                    onValueChange={setMealType}>
                                    <Tooltip>
                                        <TooltipTrigger asChild>
                                            <div className="flex items-center">
                                                <RadioGroupItem id="lunch" value={MealType.Lunch} />
                                                <Label className="pl-2" htmlFor="lunch">
                                                    <SunIcon className="size-5" />
                                                </Label>
                                            </div>
                                        </TooltipTrigger>

                                        <TooltipContent>
                                            <p>Lunch</p>
                                        </TooltipContent>
                                    </Tooltip>

                                    <Tooltip>
                                        <TooltipTrigger asChild>
                                            <div className="flex items-center">
                                                <RadioGroupItem
                                                    id="dinner"
                                                    value={MealType.Dinner}
                                                />
                                                <Label className="pl-2" htmlFor="dinner">
                                                    <MoonIcon className="size-5" />
                                                </Label>
                                            </div>
                                        </TooltipTrigger>

                                        <TooltipContent>
                                            <p>Dinner</p>
                                        </TooltipContent>
                                    </Tooltip>
                                </RadioGroup>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarGroupContent>
                </CollapsibleContent>
            </Collapsible>
        </SidebarGroup>
    );
}
