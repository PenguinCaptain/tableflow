import { ComponentProps, Fragment, useState } from "react";

import { Slider, SliderThumb, useSliderContext } from "@/components/ui/slider";
import { Tooltip, TooltipTrigger, TooltipContent } from "@/components/ui/tooltip";

export function PriceSlider({ ...props }: ComponentProps<typeof Slider>) {
    return (
        <Slider {...props}>
            <PriceSliderThumbs />
        </Slider>
    );
}

function PriceSliderThumbs() {
    const { values } = useSliderContext();
    const [activeThumb, setActiveThumb] = useState<number>(-1);

    return (
        <Fragment>
            {values.map((v, i) => (
                <Tooltip key={i} open={activeThumb === i}>
                    <TooltipTrigger asChild>
                        <SliderThumb
                            onMouseEnter={() => setActiveThumb(i)}
                            onMouseLeave={() => setActiveThumb(-1)}
                        />
                    </TooltipTrigger>
                    <TooltipContent>
                        <p>${v.toFixed(0)}</p>
                    </TooltipContent>
                </Tooltip>
            ))}
        </Fragment>
    );
}
