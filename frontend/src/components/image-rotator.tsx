"use client";

import { ComponentProps, useEffect, useState } from "react";
import Image from "next/image";

import { cn } from "@/lib/utils";

type ImageRotatorProps = {
    images: { src: string; alt: string; width: number; height: number }[];
    interval?: number;
};

export default function ImageRotator({
    images,
    interval = 3000,
    className,
    ...props
}: ImageRotatorProps & Omit<ComponentProps<typeof Image>, "src" | "alt" | "width" | "height">) {
    const [current, setCurrent] = useState(0);

    useEffect(() => {
        const timer = setInterval(() => {
            setCurrent((prev) => (prev + 1) % images.length);
        }, interval);

        return () => clearInterval(timer);
    }, [images.length, interval]);

    return (
        <div className={cn("relative overflow-hidden", className)}>
            {images.map((image, index) => (
                <Image
                    key={index}
                    alt={image.alt}
                    className={cn(
                        "absolute top-0 left-0 h-full w-full object-cover transition-opacity duration-1000",
                        index === current ? "opacity-100" : "opacity-0"
                    )}
                    height={image.height}
                    src={image.src}
                    width={image.width}
                    {...props}
                />
            ))}
        </div>
    );
}
