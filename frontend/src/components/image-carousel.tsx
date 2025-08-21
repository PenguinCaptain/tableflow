import Image from "next/image";

import { CardContent } from "@/components/ui/card";
import { Carousel, CarouselPrevious, CarouselNext, CarouselDots } from "@/components/ui/carousel";
import { CarouselContent, CarouselItem } from "@/components/ui/carousel";
import { cn } from "@/lib/utils";

export function ImageCarousel({ images, className }: { images: string[]; className?: string }) {
    return (
        <Carousel className={cn("group w-full", className)} opts={{ loop: true }}>
            <CarouselContent className="ml-0 h-full">
                {images.map((image, index) => (
                    <CarouselItem key={index} className="h-full pl-0">
                        <CardContent className="h-full p-0">
                            <Image
                                alt={image}
                                className="h-full object-cover"
                                height={600}
                                src={image}
                                width={600}
                            />
                        </CardContent>
                    </CarouselItem>
                ))}
            </CarouselContent>
            <CarouselPrevious className="absolute top-1/2 left-2 -translate-y-1/2 opacity-0 transition-opacity duration-300 group-hover:opacity-100" />
            <CarouselNext className="absolute top-1/2 right-2 -translate-y-1/2 opacity-0 transition-opacity duration-300 group-hover:opacity-100" />
            <CarouselDots className="absolute bottom-2 left-1/2 -translate-x-1/2" />
        </Carousel>
    );
}
