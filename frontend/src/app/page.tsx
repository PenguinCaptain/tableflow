"use client";
import { useState } from "react";

import { SearchBar } from "@/components/searchbar";
import { RestaurantFilterInput } from "@/graphql/graphql";
import { Card } from "@/components/ui/card";
import ImageRotator from "@/components/image-rotator";

export default function Page() {
    const [filter, setFilter] = useState<RestaurantFilterInput>({});

    const homePageImages = [
        { src: "/img/home.jpg", alt: "Home page image", width: 1000, height: 1000 },
        { src: "/img/home2.jpg", alt: "Home page image", width: 1000, height: 1000 },
    ];

    return (
        <div className="absolute top-0 left-0 h-screen w-screen">
            <div className="relative h-1/2 w-full">
                <ImageRotator className="h-full w-full" images={homePageImages} />
                <div className="to-background absolute top-0 left-0 h-full w-full bg-linear-to-b/shorter from-transparent" />

                <div className="absolute top-0 left-0 flex h-full w-full items-center justify-center">
                    <div className="container mx-auto flex flex-col items-center justify-center gap-2">
                        <h1 className="text-5xl font-bold">
                            Find the best restaurants in your area
                        </h1>
                        <p className="text-lg">
                            We have a wide range of restaurants to choose from, so you can find the
                            perfect one for you.
                        </p>
                    </div>
                </div>

                <div className="absolute right-0 bottom-0 left-0 container mx-auto">
                    <Card className="p-6">
                        <SearchBar filter={filter} setFilter={setFilter} />
                    </Card>
                </div>
            </div>
        </div>
    );
}
