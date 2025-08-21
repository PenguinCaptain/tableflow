//https://leonardomontini.dev/shadcn-autocomplete/ + tons of modifications

import { Command as CommandPrimitive } from "cmdk";
import { Check, SearchIcon, X } from "lucide-react";
import { useMemo, useState, useRef, useEffect } from "react";

import { cn } from "@/lib/utils";
import { Badge } from "@/components/ui/badge";

import { Command, CommandEmpty, CommandGroup, CommandItem, CommandList } from "./ui/command";
import { Popover, PopoverAnchor, PopoverContent } from "./ui/popover";
import { Skeleton } from "./ui/skeleton";

export type SuggestionItemGroup = {
    id: string;
    label: string;
    singleSelect?: boolean;
};

export type SuggestionItem = {
    id: string;
    label: string;
    value: string;
    type: "search" | "select";
    group?: SuggestionItemGroup;
};

type SearchInputProps = {
    selectedValue: string[];
    onSelectedValueChange: (value: string[]) => void;
    searchValue: string;
    onSearchValueChange: (value: string) => void;
    items: SuggestionItem[];
    isLoading?: boolean;
    emptyMessage?: string;
    placeholder?: string;
    className?: string;
    onExecute?: () => void;
};

export function SearchInput({
    selectedValue,
    onSelectedValueChange,
    searchValue,
    onSearchValueChange,
    items,
    isLoading,
    emptyMessage = "No items.",
    placeholder = "Search...",
    className,
    onExecute,
}: SearchInputProps) {
    const [open, setOpen] = useState(false);
    const itemCache = useRef<Record<string, SuggestionItem>>({});
    const shouldExecuteRef = useRef(false);
    const shouldExecute = shouldExecuteRef.current;

    const itemsMap = useMemo(
        () =>
            items.reduce(
                (acc, item) => {
                    acc[item.id] = item;

                    return acc;
                },
                {} as Record<string, SuggestionItem>
            ),
        [items]
    );

    useEffect(() => {
        if (!isLoading) {
            itemCache.current = itemsMap;
        }
    }, [isLoading, itemsMap]);

    const groupsMap = useMemo(() => {
        return items.reduce(
            (acc, item) => {
                if (item.group) {
                    acc[item.group.id] = item.group;
                }

                return acc;
            },
            {} as Record<string, SuggestionItemGroup>
        );
    }, [items]);

    const groupItems = useMemo(() => {
        return items.reduce(
            (acc, item) => {
                if (item.group) {
                    acc[item.group.id] = acc[item.group.id] || [];
                    acc[item.group.id].push(item);
                }

                return acc;
            },
            {} as Record<string, SuggestionItem[]>
        );
    }, [items]);

    const ungroupedItems = useMemo(() => {
        return items.filter((item) => !item.group);
    }, [items]);

    const reset = () => {
        onSelectedValueChange([]);
        onSearchValueChange("");
    };

    const handleUnselect = (value: string) => {
        onSelectedValueChange(selectedValue.filter((id) => id !== value));
    };

    const handleSelect = (value: string) => {
        onSelectedValueChange([...selectedValue, value]);
    };

    const onSelectItem = (inputValue: string) => {
        if (isLoading) {
            return;
        }

        const item = itemsMap[inputValue];

        if (!item) {
            reset();

            return;
        }

        if (item.type === "select") {
            if (selectedValue.includes(item.id)) {
                handleUnselect(item.id);
            } else {
                let currentSelection = selectedValue;

                if (item.group?.singleSelect) {
                    const items = groupItems[item.group.id];

                    for (const item of items) {
                        currentSelection = currentSelection.filter((id) => id !== item.id);
                    }
                }

                currentSelection = [...currentSelection, item.id];
                onSelectedValueChange(currentSelection);
            }
        } else {
            onSearchValueChange(item.value);
            onSearch();
        }
    };

    const onSearch = () => {
        setOpen(false);
        shouldExecuteRef.current = true;
    };

    useEffect(() => {
        if (shouldExecuteRef.current) {
            onExecute?.();
            shouldExecuteRef.current = false;
        }
    }, [onExecute, shouldExecute]);

    const SearchItem = ({ item }: { item: SuggestionItem }) => {
        return (
            <CommandItem
                className="cursor-pointer"
                value={item.id}
                onMouseDown={(e) => e.preventDefault()}
                onSelect={onSelectItem}>
                {item.type === "select" && selectedValue.includes(item.id) ? (
                    <Check className="h-4 w-4" />
                ) : null}
                {item.label}
            </CommandItem>
        );
    };

    return (
        <div className={cn("flex items-center", className)}>
            <Popover open={open} onOpenChange={setOpen}>
                <Command className="overflow-visible bg-transparent" shouldFilter={false}>
                    <PopoverAnchor asChild>
                        <div className="group border-input focus-within:ring-ring h-9 rounded-md border px-4 py-1 text-base focus-within:ring-1 focus-within:outline-hidden">
                            <div className="flex h-full flex-row items-center gap-2">
                                <SearchIcon size={16} />
                                <div className="flex min-w-0 flex-1 flex-row flex-nowrap gap-2 overflow-hidden">
                                    {selectedValue.map((itemId) => {
                                        return (
                                            <Badge
                                                key={itemId}
                                                className="min-w-12 shrink"
                                                variant="secondary">
                                                <span className="max-w-full overflow-hidden break-all text-ellipsis whitespace-nowrap">
                                                    {itemCache.current[itemId].label}
                                                </span>
                                                <button
                                                    className="ring-offset-background focus:ring-ring ml-1 rounded-full outline-hidden focus:ring-2 focus:ring-offset-2"
                                                    onClick={() => handleUnselect(itemId)}
                                                    onKeyDown={(e) => {
                                                        if (e.key === "Enter") {
                                                            handleUnselect(itemId);
                                                        }
                                                    }}
                                                    onMouseDown={(e) => {
                                                        e.preventDefault();
                                                        e.stopPropagation();
                                                    }}>
                                                    <X className="text-muted-foreground hover:text-foreground h-3 w-3" />
                                                </button>
                                            </Badge>
                                        );
                                    })}
                                    <CommandPrimitive.Input
                                        className="placeholder:text-muted-foreground flex-1 border-0 bg-transparent outline-hidden"
                                        placeholder={placeholder}
                                        value={searchValue}
                                        onFocus={() => setOpen(true)}
                                        onKeyDown={(e) => setOpen(e.key !== "Escape")}
                                        onMouseDown={() =>
                                            setOpen((open) => !!searchValue || !open)
                                        }
                                        onValueChange={onSearchValueChange}
                                    />
                                </div>
                            </div>
                        </div>
                    </PopoverAnchor>
                    {!open && <CommandList aria-hidden="true" className="hidden" />}
                    <PopoverContent
                        asChild
                        className="w-(--radix-popover-trigger-width) p-0"
                        onInteractOutside={(e) => {
                            if (
                                e.target instanceof Element &&
                                e.target.hasAttribute("cmdk-input")
                            ) {
                                e.preventDefault();
                            }
                        }}
                        onOpenAutoFocus={(e) => e.preventDefault()}>
                        <CommandList>
                            {searchValue || (ungroupedItems.length > 0 && !isLoading) ? (
                                <CommandGroup>
                                    {searchValue ? (
                                        <CommandItem
                                            className="cursor-pointer"
                                            onMouseDown={(e) => e.preventDefault()}
                                            onSelect={onSearch}>
                                            Search: &quot;{searchValue.trim()}&quot;
                                        </CommandItem>
                                    ) : null}
                                    {ungroupedItems.length > 0 && !isLoading
                                        ? ungroupedItems.map((option) => (
                                              <SearchItem key={option.id} item={option} />
                                          ))
                                        : null}
                                </CommandGroup>
                            ) : null}

                            {Object.keys(groupItems).length > 0 && !isLoading
                                ? Object.keys(groupItems).map((group) => (
                                      <CommandGroup key={group} heading={groupsMap[group].label}>
                                          {groupItems[group].map((option) => (
                                              <SearchItem key={option.id} item={option} />
                                          ))}
                                      </CommandGroup>
                                  ))
                                : null}
                            {isLoading && (
                                <CommandPrimitive.Loading>
                                    <div className="p-1">
                                        <Skeleton className="h-8 w-full" />
                                    </div>
                                </CommandPrimitive.Loading>
                            )}
                            {!isLoading ? (
                                <CommandEmpty>{emptyMessage ?? "No items."}</CommandEmpty>
                            ) : null}
                        </CommandList>
                    </PopoverContent>
                </Command>
            </Popover>
        </div>
    );
}
