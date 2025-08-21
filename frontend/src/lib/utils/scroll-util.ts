import { useEffect, useState } from "react";

export function useScrollPosition() {
    const [scrollY, setScrollY] = useState(0);

    useEffect(() => {
        const handleScroll = () => {
            setScrollY(window.scrollY);
        };

        window.addEventListener("scroll", handleScroll, { passive: true });

        // Initialize on mount
        handleScroll();

        return () => {
            window.removeEventListener("scroll", handleScroll);
        };
    }, []);

    return scrollY;
}

export function useOnTop(threshold = 10): boolean {
    const [isOnTop, setIsOnTop] = useState(true);

    useEffect(() => {
        let frameId: number;

        const check = () => {
            const y = window.scrollY;

            setIsOnTop(y <= threshold);
            frameId = requestAnimationFrame(check);
        };

        frameId = requestAnimationFrame(check);

        return () => cancelAnimationFrame(frameId);
    }, [threshold]);

    return isOnTop;
}
