import { useRouter } from "next/navigation";
import { useRef } from "react";

import {
    Card,
    CardContent,
    CardDescription,
    CardFooter,
    CardHeader,
    CardTitle,
} from "@/components/ui/card";
import { FragmentType, graphql, getFragmentData } from "@/graphql";
import { PriceLevel } from "@/graphql/graphql";
import { cn } from "@/lib/utils";
import { Rating } from "@/components/rating";
import { Separator } from "@/components/ui/separator";
import { DateAvailability } from "@/app/search/restaurant-card/date-availabilty";
import { SearchParam } from "@/lib/utils/search-util";

import { ImageCarousel } from "../../../components/image-carousel";

import { SlotAvailability } from "./slot-availability";

export const RestaurantCardDataFragment = graphql(/* GraphQL */ `
    fragment RestaurantCardData on Restaurant {
        id
        name
        area
        priceLevel
        description
        rating
        cuisines
        thumbnails
        commentCount
    }
`);

type RestaurantCardData = FragmentType<typeof RestaurantCardDataFragment>;

export function RestaurantCard({
    restaurant,
    applyingSearchParam,
    className,
}: {
    restaurant: RestaurantCardData;
    applyingSearchParam: SearchParam;
    className?: string;
}) {
    const data = getFragmentData(RestaurantCardDataFragment, restaurant);

    const dateFilter = applyingSearchParam.dateTime;
    const router = useRouter();
    // const data = {
    //     id: "res_001",
    //     name: "Sakura Bento",
    //     address: "123 Kyoto St, Tokyo, Japan",
    //     area: "Minato",
    //     description:
    //         "Sakura bento is a restaurant that serves japanese food. it is a very good restaurant. blah blah blah blah blah blah blah blah blah blah blah blah blah blah blah blah ",
    //     priceLevel: PriceLevel.Moderate,
    //     priceRange: {
    //         from: 1000,
    //         to: 2500,
    //         mealType: "LUNCH",
    //     },
    //     rating: 4.6,
    //     distance: 0.8,
    //     cuisines: ["Japanese", "Bento"],
    //     paymentOptions: [PaymentMethod.Cash, PaymentMethod.CreditCard],
    //     services: [ServiceOption.DineIn, ServiceOption.Takeout],
    //     smoking: SmokingPreference.NonSmoking,
    //     thumbnails: [
    //         "https://picsum.photos/seed/sakura1/600/600",
    //         "https://picsum.photos/seed/sakura2/600/600",
    //         "https://picsum.photos/seed/sakura3/600/600",
    //         "https://picsum.photos/seed/sakura4/600/600",
    //         "https://picsum.photos/seed/sakura5/600/600",
    //     ],
    //     commentCount: 153,
    // };

    const ignoreClick = useRef(false);

    const handleMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
        const target = e.target as HTMLElement;

        ignoreClick.current = !!target.closest("button");
    };

    const handleClick = (e: React.MouseEvent<HTMLDivElement>) => {
        if (ignoreClick.current) {
            ignoreClick.current = false;

            return;
        }

        router.push(`/restaurant/${data.id}`);
    };

    return (
        <Card
            className={cn("flex cursor-pointer flex-row gap-6 overflow-hidden p-0", className)}
            onClick={handleClick}
            onMouseDown={handleMouseDown}>
            <ImageCarousel className="basis-1/3" images={data.thumbnails} />
            <div className="flex basis-2/3 flex-col gap-4 py-6">
                <CardHeader>
                    <CardTitle className="text-lg hover:underline">{data.name}</CardTitle>
                    <CardDescription>
                        {data.area} / {data.cuisines.slice(0, 2).join(", ")}
                    </CardDescription>
                </CardHeader>
                <CardContent className="flex max-w-160 flex-col gap-2">
                    <div className="flex flex-nowrap items-center gap-2">
                        {data.rating ? (
                            <Rating readOnly value={data.rating} />
                        ) : (
                            <span className="text-muted-foreground text-sm whitespace-nowrap">
                                No Ratings
                            </span>
                        )}
                        <p className="text-muted-foreground text-sm whitespace-nowrap">
                            {data.commentCount} reviews
                        </p>
                        <Separator orientation="vertical" />
                        <PriceRange priceLevel={data.priceLevel ?? PriceLevel.Unspecified} />
                    </div>
                    <p className="text-muted-foreground line-clamp-2 overflow-hidden break-normal text-ellipsis">
                        {data.description}
                    </p>

                    {/* <p className="break-all">
                        asfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesdasfsddgbvcxesd
                    </p> */}
                </CardContent>
                <CardFooter className="overflow-auto">
                    {dateFilter ? (
                        <SlotAvailability
                            dateTime={dateFilter}
                            partySize={(applyingSearchParam.partySize as number | undefined) ?? 1}
                            restaurantId={data.id}
                        />
                    ) : (
                        <DateAvailability restaurantId={data.id} />
                    )}
                </CardFooter>
            </div>
        </Card>
    );
}

function PriceRange({ priceLevel, className }: { priceLevel: PriceLevel; className?: string }) {
    const priceMark = "$";
    let price = 0;

    switch (priceLevel) {
        case PriceLevel.Free:
            price = 0;
            break;
        case PriceLevel.Inexpensive:
            price = 1;
            break;
        case PriceLevel.Moderate:
            price = 2;
            break;
        case PriceLevel.Expensive:
            price = 3;
            break;
        case PriceLevel.VeryExpensive:
            price = 4;
            break;
        default:
            price = -1;
            break;
    }

    return price > 0 ? (
        <span className={cn("text-sm font-semibold tracking-widest", className)}>
            <span className="text-foreground">{priceMark.repeat(price)}</span>
            <span className="text-muted-foreground opacity-50">{priceMark.repeat(4 - price)}</span>
        </span>
    ) : (
        <p className="text-muted-foreground text-sm">Unspecified</p>
    );
}
