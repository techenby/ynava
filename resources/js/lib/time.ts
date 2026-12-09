import { useEffect, useState } from 'react';

/** "just now", "5m ago", "2h ago" or "3d ago" from the time given to now. */
export function timeAgo(time: string, now: number = Date.now()): string {
    const minutes = Math.floor((now - new Date(time).getTime()) / 60_000);

    if (minutes < 1) {
        return 'just now';
    }
    if (minutes < 60) {
        return `${minutes}m ago`;
    }
    if (minutes < 60 * 24) {
        return `${Math.floor(minutes / 60)}h ago`;
    }

    return `${Math.floor(minutes / (60 * 24))}d ago`;
}

/** The current time, updated every 30 seconds so "time ago" labels stay right while a page stays open. */
export function useNow(): number {
    const [now, setNow] = useState(() => Date.now());

    useEffect(() => {
        const timer = setInterval(() => setNow(Date.now()), 30_000);

        return () => clearInterval(timer);
    }, []);

    return now;
}
