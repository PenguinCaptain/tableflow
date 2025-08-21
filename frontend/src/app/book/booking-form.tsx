import Image from "next/image";

import { graphql, getFragmentData } from "@/graphql";
import { useGraphQL } from "@/lib/use-graphql";
import { RestaurantPreviewDataFragment } from "@/graphql/graphql";

export const RestaurantPreviewDataFragment = graphql(/* GraphQL */ `
    fragment RestaurantPreviewData on Restaurant {
        id
        name
        thumbnails
    }
`);

export const RestaurantPreviewQuery = graphql(/* GraphQL */ `
    query RestaurantPreview($id: ID!) {
        restaurant(id: $id) {
            ...RestaurantPreviewData
        }
    }
`);

export function BookingForm({
    restaurantId,
    timeSlotId,
}: {
    restaurantId: string;
    timeSlotId: string;
}) {
    const { data, isLoading } = useGraphQL(RestaurantPreviewQuery, { id: restaurantId });

    return <div>BookingForm</div>;
}

function RestaurantPreview({ restaurant }: { restaurant: RestaurantPreviewDataFragment }) {
    const data = getFragmentData(RestaurantPreviewDataFragment, restaurant);

    return (
        <div className="flex gap-2">
            <Image alt={data.name} height={100} src={data.thumbnails[0]} width={100} />
            <div className="flex flex-col gap-2">
                <h1 className="text-2xl font-bold">{data.name}</h1>
            </div>
        </div>
    );
}
