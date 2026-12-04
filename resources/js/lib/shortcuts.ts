import { useEffect } from 'react';

/** Whether a key press is someone typing in a field, which shortcuts leave alone. */
function isTyping(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null;
    return !!target?.closest('input, textarea, select, [contenteditable="true"]');
}

/**
 * Runs `action` when one of `keys` is pressed, like "Meta+," or "Escape", unless
 * someone is typing in a field or something else (a menu closing) already handled it.
 */
export function useShortcut(keys: string[], action: () => void) {
    useEffect(() => {
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.defaultPrevented || isTyping(event)) return;
            const pressed = `${event.metaKey ? 'Meta+' : ''}${event.key}`;
            if (!keys.includes(pressed)) return;

            event.preventDefault();
            action();
        };

        window.addEventListener('keydown', onKeyDown);
        return () => window.removeEventListener('keydown', onKeyDown);
    });
}
