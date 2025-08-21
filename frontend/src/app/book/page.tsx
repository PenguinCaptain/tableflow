import { auth } from "@/auth";

export default async function Page({
    searchParams,
}: {
    searchParams: { restaurantId: string; timeSlotId: string; partySize: string };
}) {
    const { restaurantId, timeSlotId, partySize } = await searchParams;

    const session = await auth();

    return <div className="py-10" />;
}
