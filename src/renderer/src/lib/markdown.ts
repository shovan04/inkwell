import MarkdownIt from "markdown-it";
import markdownItKatex from "@vscode/markdown-it-katex";
import taskLists from "markdown-it-task-lists";
import hljs from "highlight.js/lib/common";
import { slugifyHeading } from "./toc";
import { stripFrontmatter } from "./text";
import { NOTE_LINK_PREFIX, parseNoteHref } from "./links";

export interface RenderOptions {
	/** Resolves `[[Wiki Links]]` to real notes. Return null to leave the text untouched. */
	resolveWikiLink?: (title: string) => { id: string; title: string } | null;
}

export function escapeHtml(s: string): string {
	return s
		.replace(/&/g, "&amp;")
		.replace(/</g, "&lt;")
		.replace(/>/g, "&gt;")
		.replace(/"/g, "&quot;")
		.replace(/'/g, "&#39;");
}

interface RenderEnv {
	slugs: Map<string, number>;
	[key: string]: unknown;
}

const md = new MarkdownIt({
	html: false,
	linkify: true,
	typographer: false,
	breaks: false,
});

md.use(markdownItKatex as never, { throwOnError: false });
// enabled: true keeps the checkboxes interactive (no `disabled` attribute); clicks are handled
// in MarkdownPreview, which flips the matching task marker in the note body.
md.use(taskLists as never, { enabled: true, label: false });

/** Adds ids to headings so anchors / internal links work, deduplicating repeats per render. */
md.renderer.rules.heading_open = (tokens, idx, options, env, self) => {
	const token = tokens[idx];
	const inline = tokens[idx + 1];
	const text = inline && inline.type === "inline" ? inline.content : "";
	const base = slugifyHeading(text);
	const slugs = (env as unknown as RenderEnv).slugs;
	const seen = slugs.get(base) ?? 0;
	slugs.set(base, seen + 1);
	token.attrSet("id", seen === 0 ? base : `${base}-${seen}`);
	return self.renderToken(tokens, idx, options);
};

const defaultLinkOpen =
	md.renderer.rules.link_open ??
	((tokens, idx, options, _env, self) =>
		self.renderToken(tokens, idx, options));

md.renderer.rules.link_open = (tokens, idx, options, env, self) => {
	const token = tokens[idx];
	const href = String(token.attrGet("href") ?? "");
	const noteHref = parseNoteHref(href);
	if (noteHref) {
		token.attrSet("data-note-id", noteHref.id);
		if (noteHref.anchor) token.attrSet("data-anchor", noteHref.anchor);
		token.attrJoin("class", "note-link");
	} else if (/^https?:\/\//i.test(href)) {
		token.attrSet("target", "_blank");
		token.attrSet("rel", "noopener noreferrer");
	}
	return defaultLinkOpen(tokens, idx, options, env, self);
};

md.renderer.rules.image = (tokens, idx, options, env, self) => {
	tokens[idx].attrSet("loading", "lazy");
	return self.renderToken(tokens, idx, options);
};

md.renderer.rules.table_open = () => '<div class="table-wrap"><table>\n';
md.renderer.rules.table_close = () => "</table></div>\n";

/** Code fences → highlighted blocks with a language header and copy button; mermaid blocks get a placeholder. */
md.renderer.rules.fence = (tokens, idx) => {
	const token = tokens[idx];
	const info = token.info ? md.utils.unescapeAll(token.info).trim() : "";
	const lang = info.split(/\s+/g)[0] ?? "";
	const code = token.content;

	if (lang.toLowerCase() === "mermaid") {
		const encoded = encodeURIComponent(code);
		return `<div class="mermaid-block" data-mermaid="${encoded}"><pre class="mermaid-fallback">${escapeHtml(code)}</pre></div>\n`;
	}

	let highlighted: string | null = null;
	if (lang && hljs.getLanguage(lang)) {
		try {
			highlighted = hljs.highlight(code, {
				language: lang,
				ignoreIllegals: true,
			}).value;
		} catch {
			highlighted = null;
		}
	}
	if (highlighted === null) highlighted = escapeHtml(code);

	const label = lang ? escapeHtml(lang) : "text";
	return (
		`<div class="code-block" data-lang="${escapeHtml(lang)}">` +
		`<div class="code-block-head"><span class="code-block-lang">${label}</span>` +
		`<button type="button" class="code-copy-btn" data-copy-code>Copy</button></div>` +
		`<pre><code class="hljs${lang ? ` language-${escapeHtml(lang)}` : ""}">${highlighted}</code></pre>` +
		`</div>\n`
	);
};

/** Replaces [[Note title]] / [[Note title|alias]] outside code fences and inline code. */
function resolveWikiLinks(
	src: string,
	resolve: NonNullable<RenderOptions["resolveWikiLink"]>,
): string {
	const lines = src.replace(/\r\n/g, "\n").split("\n");
	let fence: string | null = null;
	const out: string[] = [];

	const replaceInText = (text: string): string =>
		text.replace(/\[\[([^\]\n]+?)\]\]/g, (match, inner: string) => {
			const [rawTitle, rawAlias] = inner.split("|");
			const title = rawTitle.trim();
			const alias = (rawAlias ?? rawTitle).trim();
			const found = resolve(title);
			if (!found) return match;
			return `[${alias}](${NOTE_LINK_PREFIX}${encodeURIComponent(found.id)})`;
		});

	for (const line of lines) {
		const fenceMatch = line.match(/^\s{0,3}(```+|~~~+)/);
		if (fenceMatch) {
			if (fence === null) fence = fenceMatch[1][0];
			else if (fenceMatch[1][0] === fence) fence = null;
			out.push(line);
			continue;
		}
		if (fence) {
			out.push(line);
			continue;
		}
		// Keep inline code spans untouched.
		const parts = line.split(/(`+[^`]*`+)/g);
		out.push(
			parts
				.map((part, i) => (i % 2 === 1 ? part : replaceInText(part)))
				.join(""),
		);
	}
	return out.join("\n");
}

export function renderMarkdown(
	src: string,
	options: RenderOptions = {},
): string {
	const env: RenderEnv = { slugs: new Map() };
	let prepared = stripFrontmatter(src.replace(/\r\n/g, "\n"));
	if (options.resolveWikiLink)
		prepared = resolveWikiLinks(prepared, options.resolveWikiLink);
	try {
		return md.render(prepared, env as never);
	} catch (err) {
		console.error("[inkwell] markdown render failed", err);
		return `<pre>${escapeHtml(src)}</pre>`;
	}
}

/** Plain text preview of a note link label, e.g. "Title (L5-L8)" or "Title (#setup)". */
export function noteLinkAnchorLabel(href: string): string {
	const hash = href.indexOf("#");
	if (hash === -1) return "";
	const anchor = href.slice(hash + 1);
	if (/^L\d+(-L\d+)?$/i.test(anchor)) return ` (${anchor.toUpperCase()})`;
	if (anchor.toLowerCase().startsWith("l")) return ` (${anchor.toUpperCase()})`;
	return ` (#${decodeURIComponent(anchor)})`;
}
