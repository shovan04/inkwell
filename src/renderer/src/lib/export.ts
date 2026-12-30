import type { Notebook, Note, Tag } from "../types";
import type { Theme } from "../data/themes";
import { notebookPathLabel } from "./notebooks";
import { formatDateTime } from "./time";

function yamlString(s: string): string {
	return (
		'"' +
		s.replace(/\\/g, "\\\\").replace(/"/g, '\\"').replace(/\n/g, "\\n") +
		'"'
	);
}

/** Markdown export with a small YAML header so the file is portable and self-describing. */
export function noteToMarkdown(
	note: Note,
	notebooks: Notebook[],
	tags: Tag[],
): string {
	const tagNames = note.tags
		.map((id) => tags.find((t) => t.id === id)?.name)
		.filter((n): n is string => Boolean(n));
	const path = notebookPathLabel(notebooks, note.bookId);
	const title = note.title.trim() || "Untitled";
	const lines: string[] = ["---"];
	lines.push(`title: ${yamlString(title)}`);
	if (path) lines.push(`notebook: ${yamlString(path)}`);
	lines.push(`tags: [${tagNames.map(yamlString).join(", ")}]`);
	lines.push(`status: ${note.status}`);
	if (note.pinned) lines.push("pinned: true");
	lines.push(`created: ${new Date(note.createdAt).toISOString()}`);
	lines.push(`updated: ${new Date(note.updatedAt).toISOString()}`);
	lines.push("---", "");
	const body = note.body.replace(/\r\n/g, "\n");
	const firstLine = body.trimStart().split("\n")[0]?.trim().toLowerCase();
	if (firstLine !== `# ${title}`.toLowerCase()) lines.push(`# ${title}`, "");
	lines.push(body);
	return lines.join("\n").replace(/\n+$/, "") + "\n";
}

/** Standalone HTML export: a self-contained page using the active theme's colors. */
export function noteToHtml(
	note: Note,
	renderedBody: string,
	theme: Theme,
): string {
	const title = note.title.trim() || "Untitled";
	const dark = theme.appearance === "dark";
	return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escapeForHtml(title)}</title>
<style>
  :root { color-scheme: ${dark ? "dark" : "light"}; }
  body { margin: 0; background: ${theme.editor}; color: ${theme.text}; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif; line-height: 1.7; }
  main { max-width: 760px; margin: 0 auto; padding: 56px 28px 96px; }
  h1, h2, h3, h4 { color: ${theme.preview.heading}; line-height: 1.3; margin: 1.6em 0 .55em; }
  h1 { font-size: 2em; margin-top: 0; } h2 { font-size: 1.5em; } h3 { font-size: 1.2em; }
  p, ul, ol, blockquote, .table-wrap, .code-block { margin: 0 0 1em; }
  a { color: ${theme.preview.link}; }
  blockquote { margin-left: 0; padding: .25em 1em; border-left: 3px solid ${theme.preview.quoteBar}; color: ${theme.textSecondary}; }
  hr { border: 0; border-top: 1px solid ${theme.preview.hr}; margin: 2em 0; }
  code { font-family: "SF Mono", Menlo, Consolas, monospace; font-size: .88em; background: ${theme.code}; padding: .15em .38em; border-radius: 4px; }
  pre { background: ${theme.code}; padding: 14px 16px; border-radius: 8px; overflow: auto; }
  pre code { background: none; padding: 0; }
  .code-block { border: 1px solid ${theme.border}; border-radius: 8px; overflow: hidden; }
  .code-block-head { display: flex; justify-content: space-between; padding: 6px 12px; background: ${theme.codeHeader}; font-size: 12px; color: ${theme.textMuted}; }
  .code-copy-btn { display: none; }
  .code-block pre { margin: 0; border-radius: 0; }
  table { border-collapse: collapse; width: 100%; }
  th, td { border: 1px solid ${theme.border}; padding: 6px 12px; text-align: left; }
  th { background: ${theme.codeHeader}; }
  img { max-width: 100%; }
  .mermaid-block { margin: 1em 0; text-align: center; }
  .task-list-item { list-style: none; } .task-list-item-checkbox { margin-right: .5em; }
  details { color: ${theme.textSecondary}; }
  mark { background: ${theme.warning}; color: inherit; }
</style>
</head>
<body>
<main>
<h1>${escapeForHtml(title)}</h1>
${renderedBody}
<hr>
<p style="color:${theme.textMuted};font-size:12px">Exported from Inkwell · ${escapeForHtml(formatDateTime(Date.now()))}</p>
</main>
</body>
</html>
`;
}

function escapeForHtml(s: string): string {
	return s
		.replace(/&/g, "&amp;")
		.replace(/</g, "&lt;")
		.replace(/>/g, "&gt;")
		.replace(/"/g, "&quot;");
}
