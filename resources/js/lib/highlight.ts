import {
    type BundledLanguage,
    type Highlighter,
    type ThemedToken,
    bundledLanguages,
    createHighlighter,
    createJavaScriptRegexEngine,
} from 'shiki';

export type { ThemedToken };

const theme = 'github-light';

/** Names Shiki doesn't take from a file's extension or name on its own. */
const languagesByName: Record<string, BundledLanguage> = {
    dockerfile: 'docker',
    makefile: 'make',
    '.env': 'dotenv',
    'cargo.lock': 'toml',
};

let highlighter: Promise<Highlighter> | null = null;

/** The language to highlight a file as, from its name, or null when Shiki doesn't know it. */
export function languageOf(path: string): BundledLanguage | null {
    const name = path.split('/').pop()?.toLowerCase() ?? '';
    if (name in languagesByName) {
        return languagesByName[name];
    }

    if (name.endsWith('.blade.php')) {
        return 'blade';
    }

    const extension = name.includes('.') ? name.split('.').pop()! : name;

    return extension in bundledLanguages ? (extension as BundledLanguage) : null;
}

/**
 * Tokens for each of the lines, highlighted as one stretch of code so strings and comments that span lines come out
 * right. Each language's grammar loads the first time a file needs it.
 */
export async function highlight(lines: string[], language: BundledLanguage): Promise<ThemedToken[][]> {
    highlighter ??= createHighlighter({ themes: [theme], langs: [], engine: createJavaScriptRegexEngine() });
    const loaded = await highlighter;

    if (!loaded.getLoadedLanguages().includes(language)) {
        await loaded.loadLanguage(language);
    }

    return loaded.codeToTokensBase(lines.join('\n'), { lang: language, theme });
}
