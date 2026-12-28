/**
 * Names for the bundled scripts that depend only on what they hold. Bun's own [hash] also takes in the folder the build
 * runs in, so the same commit built in another folder renamed every script, and a returning visitor fetched them all
 * again. Here a script's name comes from its bytes, with the names of the other scripts blanked, and from the same for
 * every script it reaches, so a change anywhere below a script renames it and everything that leads to it.
 */
export interface Script {
  /** Bun's file name, such as `home-ertsy2sv.js`. */
  name: string;
  text: string;
}

const stem = (name: string) => name.replace(/-[a-z0-9]+\.js$/, "");

/** Each Bun name, mapped to its name by content. */
export function byContent(scripts: readonly Script[], hash: (text: string) => string): Map<string, string> {
  const names = scripts.map((s) => s.name);
  const blank = (text: string) => names.reduce((t, n) => t.replaceAll(n, `${stem(n)}.js`), text);
  const own = scripts.map((s) => hash(blank(s.text)));
  const links = scripts.map((s) => names.flatMap((n, j) => (n !== s.name && s.text.includes(n) ? [j] : [])));
  const renamed = new Map<string, string>();
  scripts.forEach((s, i) => {
    // Every script this one reaches, itself included. A Set's iteration also visits what is added during it.
    const reached = new Set([i]);
    for (const j of reached) for (const k of links[j]!) reached.add(k);
    renamed.set(s.name, `${stem(s.name)}-${hash([...reached].map((j) => own[j]).sort().join(" "))}.js`);
  });
  if (new Set(renamed.values()).size !== renamed.size) throw Error("Two scripts came out with the same name");
  return renamed;
}

/** The text with every Bun name in it replaced by its name by content, in one pass. */
export function rename(text: string, renamed: ReadonlyMap<string, string>): string {
  if (!renamed.size) return text;
  const any = new RegExp([...renamed.keys()].map((n) => n.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|"), "g");
  return text.replace(any, (n) => renamed.get(n)!);
}
