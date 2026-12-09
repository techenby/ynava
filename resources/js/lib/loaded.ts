/** What one source, like Jira or GitHub, gave a page: its data, or why it couldn't. */
export type Loaded<T> = T | { error: string };

export function errorOf<T>(loaded: Loaded<T>): string | null {
    const isFailure = typeof loaded === 'object' && loaded !== null && !Array.isArray(loaded) && 'error' in loaded;

    return isFailure ? (loaded as { error: string }).error : null;
}

/** The source's data, or `fallback` when it failed. */
export function readyOr<T>(loaded: Loaded<T>, fallback: T): T {
    return errorOf(loaded) === null ? (loaded as T) : fallback;
}
