import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { createPortal } from 'react-dom';

interface Props {
    /** The button it opens from. */
    anchor: HTMLElement;
    onClose: () => void;
    /** Line up with the anchor's right edge (menus) or its left edge (pickers). */
    align?: 'start' | 'end';
    className?: string;
    label: string;
    role?: 'menu' | 'dialog';
    children: ReactNode;
}

const GAP = 6;

/**
 * A panel that opens from a button: below it, or above when there isn't room. Escape, a click
 * outside, or scrolling the page away closes it.
 */
export default function Popover({
    anchor,
    onClose,
    align = 'end',
    className = '',
    label,
    role = 'dialog',
    children,
}: Props) {
    const panel = useRef<HTMLDivElement>(null);
    const [position, setPosition] = useState<{ top: number; left: number } | null>(null);

    useLayoutEffect(() => {
        const place = () => {
            if (!panel.current) return;
            const button = anchor.getBoundingClientRect();
            const { width, height } = panel.current.getBoundingClientRect();
            const fitsBelow = button.bottom + GAP + height <= window.innerHeight - 8;
            const top = fitsBelow ? button.bottom + GAP : Math.max(8, button.top - GAP - height);
            const left = align === 'end' ? button.right - width : button.left;

            setPosition({ top, left: Math.min(Math.max(8, left), window.innerWidth - width - 8) });
        };

        place();
        window.addEventListener('resize', place);
        window.addEventListener('scroll', place, true);
        return () => {
            window.removeEventListener('resize', place);
            window.removeEventListener('scroll', place, true);
        };
    }, [anchor, align]);

    useEffect(() => {
        const onPointerDown = (event: PointerEvent) => {
            const target = event.target as Node;
            if (!panel.current?.contains(target) && !anchor.contains(target)) onClose();
        };
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                onClose();
                anchor.focus();
            }
        };
        document.addEventListener('pointerdown', onPointerDown);
        document.addEventListener('keydown', onKeyDown);
        return () => {
            document.removeEventListener('pointerdown', onPointerDown);
            document.removeEventListener('keydown', onKeyDown);
        };
    }, [anchor, onClose]);

    return createPortal(
        <div
            ref={panel}
            role={role}
            aria-label={label}
            className={`popover ${className}`}
            style={{ top: position?.top ?? 0, left: position?.left ?? 0, visibility: position ? 'visible' : 'hidden' }}
        >
            {children}
        </div>,
        document.body,
    );
}
