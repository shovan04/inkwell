//! Built-in note templates and template processing.
//!
//! Ported from the Electron app's template catalog. Template bodies support
//! `{{date}}`, `{{time}}`, `{{datetime}}`, `{{title}}`, `{% uuid %}` and
//! `> # !Instruction` blockquotes that are stripped on creation.

use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone)]
pub struct BuiltinTemplate {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub tags: &'static [&'static str],
    pub status: &'static str,
    pub new_title: &'static str,
    pub body: &'static str,
}

pub const BUILTIN_TEMPLATES: &[BuiltinTemplate] = &[
    BuiltinTemplate {
        id: "feature-plan",
        name: "Feature plan",
        category: "Planning",
        description: "Shape a feature before writing code: problem, goals, approach and open questions.",
        tags: &["planning"],
        status: "active",
        new_title: "Feature plan — {{date}}",
        body: r#"> # !Instructions
> Fill in every section. Keep the problem statement to two sentences, and list at least one non-goal.

## Problem

What problem are we solving, and for whom?

## Goals

- [ ] 
- [ ] 

## Non-goals

- What is explicitly out of scope?

## Proposed approach

Describe the shape of the solution. Link related notes like [[Markdown & Live Preview]].

## Open questions

- [ ] 

## Tasks

- [ ] 
"#,
    },
    BuiltinTemplate {
        id: "implementation-plan",
        name: "Implementation plan",
        category: "Planning",
        description: "Turn an agreed design into ordered, testable steps.",
        tags: &["planning"],
        status: "active",
        new_title: "Implementation plan — {{date}}",
        body: r#"## Context

Why are we doing this now?

## Scope

- **In scope:** 
- **Out of scope:** 

## Steps

1. 
2. 
3. 

## Testing

- [ ] Unit tests
- [ ] Manual check: 

## Rollout

- Migration needed? 
- Rollback plan: 
"#,
    },
    BuiltinTemplate {
        id: "refactoring-plan",
        name: "Refactoring plan",
        category: "Planning",
        description: "Restructure code safely by pinning down behavior that must not change.",
        tags: &["planning"],
        status: "active",
        new_title: "Refactoring plan — {{date}}",
        body: r#"## Current state

What hurts today? Describe the behavior, not the fix.

## Desired state

What should be true when this is done?

## Constraints

- Behavior that must not change:
- Deadlines or compatibility requirements:

## Steps

- [ ] Step 1
- [ ] Step 2

## Verification

- [ ] Existing tests pass
- [ ] Manually exercised: 
"#,
    },
    BuiltinTemplate {
        id: "project-brief",
        name: "Project brief",
        category: "Planning",
        description: "A one-page summary of a project that anyone can read.",
        tags: &["project"],
        status: "active",
        new_title: "Project brief — ",
        body: r#"## Summary

One paragraph anyone can read.

## Why now

## Success looks like

- 

## Milestones

| Milestone | Date | Status |
| --- | --- | --- |
| Kickoff | | |

## Risks

- 
"#,
    },
    BuiltinTemplate {
        id: "test-plan",
        name: "Test plan",
        category: "Planning",
        description: "Decide what to verify and how before shipping.",
        tags: &["planning"],
        status: "active",
        new_title: "Test plan — ",
        body: r#"## Scope

What is being tested, and what is not?

## Environments

- OS / runtime:
- Data:

## Cases

| # | Scenario | Steps | Expected | Result |
| --- | --- | --- | --- | --- |
| 1 | | | | |

## Edge cases

- [ ] Empty state
- [ ] Very long input
- [ ] Offline / slow network
- [ ] Permissions denied

## Sign-off

- [ ] All critical cases pass
"#,
    },
    BuiltinTemplate {
        id: "bug-report",
        name: "Bug report",
        category: "Debugging",
        description: "Describe a bug reproducibly so it can be fixed without guessing.",
        tags: &["bug"],
        status: "active",
        new_title: "Bug — ",
        body: r#"## Summary

One sentence describing the bug.

## Steps to reproduce

1. 
2. 
3. 

## Expected behavior

## Actual behavior

## Environment

- App version:
- OS:

## Notes

Logs, screenshots, or hypotheses.
"#,
    },
    BuiltinTemplate {
        id: "crash-investigation",
        name: "Crash investigation",
        category: "Debugging",
        description: "Track what you know about a crash: impact, evidence, hypothesis.",
        tags: &["bug"],
        status: "active",
        new_title: "Crash — ",
        body: r#"## Symptom

What crashes, when, and how often?

## Impact

Who is affected and how badly?

## Reproduction

- [ ] Reproducible consistently
- Steps:

## Evidence

- Stack trace:
- Logs:
- Recent changes:

## Hypothesis

## Next steps

- [ ] 
"#,
    },
    BuiltinTemplate {
        id: "troubleshooting-log",
        name: "Troubleshooting log",
        category: "Debugging",
        description: "Keep a log of attempts while debugging so you never try the same thing twice.",
        tags: &["bug"],
        status: "active",
        new_title: "Troubleshooting — ",
        body: r#"## Problem

## What I tried

| Attempt | Result |
| --- | --- |
| | |

## Root cause

## Fix

## Prevention

- [ ] Add a test or check
"#,
    },
    BuiltinTemplate {
        id: "adr",
        name: "Architecture decision record",
        category: "Documentation",
        description: "Record a technical decision, its context and its consequences.",
        tags: &["architecture"],
        status: "completed",
        new_title: "ADR — ",
        body: r#"## Status

Proposed · {{date}}

## Context

What forces are at play? Constraints, requirements and assumptions.

## Decision

What we decided, stated in one or two sentences.

## Consequences

- Positive:
- Negative:
- Follow-ups:

## Alternatives considered

| Option | Why not |
| --- | --- |
| | |
"#,
    },
    BuiltinTemplate {
        id: "meeting-notes",
        name: "Meeting notes",
        category: "Documentation",
        description: "Agenda, decisions and action items in one place.",
        tags: &["meeting"],
        status: "none",
        new_title: "Meeting — {{date}}",
        body: r#"**Date:** {{date}}  
**Attendees:** 

## Agenda

1. 

## Decisions

- 

## Action items

- [ ] Owner — task (due )
"#,
    },
    BuiltinTemplate {
        id: "runbook",
        name: "Runbook",
        category: "Documentation",
        description: "Step-by-step operational instructions for a repeatable procedure.",
        tags: &["ops"],
        status: "none",
        new_title: "Runbook — ",
        body: r#"## Purpose

When to use this runbook.

## Prerequisites

- Access to:
- Tools:

## Steps

1. 
2. 

## Verify

- [ ] 

## Rollback

1. 

## Escalation

Who to contact if this fails.
"#,
    },
    BuiltinTemplate {
        id: "concept-deep-dive",
        name: "Concept deep dive",
        category: "Learning",
        description: "Explain a concept to yourself until the gaps show.",
        tags: &["learning"],
        status: "active",
        new_title: "Concept — ",
        body: r#"## In one sentence

Explain the concept as simply as possible.

## Why it matters

## How it works

## Example

```
code or concrete example
```

## Trade-offs and limits

- 

## Questions I still have

- [ ] 
"#,
    },
    BuiltinTemplate {
        id: "codebase-exploration",
        name: "Codebase exploration",
        category: "Learning",
        description: "Map an unfamiliar codebase from entry points to data flow.",
        tags: &["learning"],
        status: "active",
        new_title: "Explore — ",
        body: r#"## Goal

What am I trying to understand?

## Entry points

- File / module:
- Command to run:

## Flow

1. Request enters at…
2. 
3. 

## Key data structures

## Open questions

- [ ] 
"#,
    },
    BuiltinTemplate {
        id: "reading-notes",
        name: "Reading notes",
        category: "Learning",
        description: "Capture the big idea, quotes and applications from something you read.",
        tags: &["reading"],
        status: "none",
        new_title: "Reading notes — ",
        body: r#"**Source:** 
**Author:** 
**Finished:** {{date}}

## Big idea

## Notes

- 

## Quotes

> 

## How I will use this

- 
"#,
    },
    BuiltinTemplate {
        id: "daily-report",
        name: "Daily report",
        category: "Productivity",
        description: "A short end-of-day wrap-up: done, in progress, blockers, tomorrow.",
        tags: &["report"],
        status: "active",
        new_title: "Daily report — {{date}}",
        body: r#"## Done today

- 

## In progress

- 

## Blockers

- 

## Plan for tomorrow

- [ ] 
"#,
    },
    BuiltinTemplate {
        id: "weekly-review",
        name: "Weekly review",
        category: "Productivity",
        description: "Reflect on the week and pick the focus for the next one.",
        tags: &["review"],
        status: "active",
        new_title: "Weekly review — {{date}}",
        body: r#"## Wins

- 

## What moved forward

- 

## What stalled

- 

## Lessons

- 

## Focus for next week

- [ ] 
"#,
    },
    BuiltinTemplate {
        id: "chore",
        name: "Chore",
        category: "Productivity",
        description: "A small maintenance task with a clear definition of done.",
        tags: &["chore"],
        status: "active",
        new_title: "Chore — ",
        body: r#"## Task

## Definition of done

- [ ] 

## Notes

"#,
    },
    BuiltinTemplate {
        id: "idea",
        name: "Idea",
        category: "Brainstorming",
        description: "Capture a spark and give it one tiny next step.",
        tags: &["idea"],
        status: "active",
        new_title: "Idea — ",
        body: r#"## The idea

## Why it could be great

## What would have to be true

## Tiny next step

- [ ] 
"#,
    },
    BuiltinTemplate {
        id: "options-comparison",
        name: "Options comparison",
        category: "Brainstorming",
        description: "Lay out the options against criteria before choosing.",
        tags: &["decision"],
        status: "active",
        new_title: "Decision — ",
        body: r#"## Decision to make

## Options

| Option | Pros | Cons | Effort |
| --- | --- | --- | --- |
| A | | | |
| B | | | |

## Criteria

- 

## Verdict

- 
"#,
    },
];

#[derive(Debug, Clone)]
pub struct TemplateEntry {
    pub key: String,
    pub kind: &'static str,
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub tags: Vec<String>,
    pub status: String,
    pub new_title: String,
    pub body: String,
    pub note_id: Option<String>,
}

/// Custom templates first, then built-ins in their authored order.
pub fn list_all_templates(notes: &[crate::data::Note], tags: &[crate::data::Tag]) -> Vec<TemplateEntry> {
    let tag_name = |id: &str| -> String {
        tags.iter()
            .find(|t| &t.id == id)
            .map(|t| t.name.clone())
            .unwrap_or_else(|| id.to_string())
    };
    let mut entries: Vec<TemplateEntry> = notes
        .iter()
        .filter(|n| n.isTemplate && n.deletedAt.is_none())
        .map(|n| TemplateEntry {
            key: format!("custom:{}", n.id),
            kind: "custom",
            id: n.id.clone(),
            name: if n.title.trim().is_empty() { "Untitled template".into() } else { n.title.clone() },
            category: "Custom".into(),
            description: crate::preview::strip_markdown(&n.body)
                .chars()
                .take(120)
                .collect(),
            tags: n.tags.iter().map(|id| tag_name(id)).collect(),
            status: n.status.clone(),
            new_title: String::new(),
            body: n.body.clone(),
            note_id: Some(n.id.clone()),
        })
        .collect();
    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    for t in BUILTIN_TEMPLATES {
        entries.push(TemplateEntry {
            key: format!("builtin:{}", t.id),
            kind: "builtin",
            id: t.id.to_string(),
            name: t.name.to_string(),
            category: t.category.to_string(),
            description: t.description.to_string(),
            tags: t.tags.iter().map(|s| s.to_string()).collect(),
            status: t.status.to_string(),
            new_title: t.new_title.to_string(),
            body: t.body.to_string(),
            note_id: None,
        });
    }
    entries
}

fn format_date(ts: i64) -> String {
    let days = ts.div_euclid(86_400_000);
    let (y, m, d) = crate::data::civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn format_time(ts: i64) -> String {
    let secs = ts.div_euclid(1000).rem_euclid(86_400);
    format!("{:02}:{:02}", secs / 3600, (secs % 3600) / 60)
}

fn uuid(ts: i64) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let x = ts ^ ((n as i64) << 32) ^ (std::process::id() as i64);
    format!("{x:032x}")
}

/// Replaces placeholders and strips instruction blockquotes.
pub fn process_template_text(source: &str, title: Option<&str>, ts: i64) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let normalized = source.replace("\r\n", "\n");
    let mut lines = normalized.split('\n');
    let mut skip_quote = false;
    for line in lines.by_ref() {
        if skip_quote {
            if line.trim_start().starts_with('>') {
                continue;
            }
            skip_quote = false;
        }
        let trimmed = line.trim_start();
        if let Some(after_gt) = trimmed.strip_prefix('>') {
            let after_gt = after_gt.trim_start();
            if let Some(hash) = after_gt.strip_prefix('#')
                && hash.trim_start().starts_with('!')
            {
                skip_quote = true;
                continue;
            }
        }
        kept.push(line);
    }
    let date = format_date(ts);
    let time = format_time(ts);
    let datetime = format!("{date} {time}");
    let title = title.unwrap_or("");
    let mut out = kept.join("\n");
    out = out.replace("{{datetime}}", &datetime);
    out = out.replace("{{date}}", &date);
    out = out.replace("{{time}}", &time);
    out = out.replace("{{title}}", title);
    // Liquid-ish `{{ 'now' | date: ... }}`.
    let mut result = String::new();
    let mut rest = out.as_str();
    while let Some(offset) = rest.find("{{ 'now' | date:") {
        result.push_str(&rest[..offset]);
        let tail = &rest[offset..];
        let after_colon = tail.split(':').nth(1).unwrap_or("");
        let fmt = after_colon
            .trim()
            .trim_start_matches('\'')
            .split('\'')
            .next()
            .unwrap_or("%Y-%m-%d %H:%M");
        let value = if fmt.contains("%Y-%m-%d %H:%M") {
            datetime.clone()
        } else if fmt.contains("%H:%M") {
            time.clone()
        } else if fmt.contains("%Y-%m-%d") {
            date.clone()
        } else {
            datetime.clone()
        };
        result.push_str(&value);
        let end = tail.find("}}").map(|e| offset + e + 2).unwrap_or(rest.len());
        rest = &rest[end..];
    }
    result.push_str(rest);
    result.replace("{% uuid %}", &uuid(ts)).trim_start().to_string()
}

/// Renders a template's `newTitle` (which may be empty).
pub fn render_template_text(template: &str, ts: i64) -> String {
    process_template_text(template, None, ts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed_ts() -> i64 {
        1_700_000_000_000
    }

    #[test]
    fn strips_instruction_blockquotes() {
        let src = "> # ! Instructions\n> Do not paste this.\n\nReal body {{title}}.\n";
        let out = process_template_text(src, Some("Note"), fixed_ts());
        assert!(!out.contains("Instructions"));
        assert!(!out.contains("Do not paste this"));
        assert!(out.contains("Real body Note."));
    }

    #[test]
    fn fills_placeholders_and_uuid() {
        let out = process_template_text(
            "{{title}} | {{date}} | {{time}} | {{datetime}} | {% uuid %}",
            Some("My note"),
            fixed_ts(),
        );
        let date = format_date(fixed_ts());
        let time = format_time(fixed_ts());
        assert!(out.starts_with("My note | "));
        assert!(out.contains(&date));
        assert!(out.contains(&time));
        assert!(out.contains(&format!("{date} {time}")));
        let uuid_part = out.rsplit(" | ").next().unwrap();
        assert_eq!(uuid_part.len(), 32);
        assert!(uuid_part.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn renders_liquid_date() {
        let out = process_template_text("{{ 'now' | date: '%Y-%m-%d' }}", None, fixed_ts());
        assert_eq!(out, format_date(fixed_ts()));
    }

    #[test]
    fn lists_custom_templates_first_with_tag_names() {
        let tag = crate::data::Tag {
            id: "tag-1".into(),
            name: "Rust".into(),
            color: "#ff0000".into(),
        };
        let note = crate::data::Note {
            id: "note-t1".into(),
            title: "My template".into(),
            body: "Body".into(),
            bookId: "book-1".into(),
            tags: vec!["tag-1".into()],
            status: "none".into(),
            pinned: false,
            createdAt: 0,
            updatedAt: 0,
            deletedAt: None,
            isTemplate: true,
            trashedFromBookId: None,
        };
        let entries = list_all_templates(&[note], &[tag]);
        assert_eq!(entries.len(), 1 + BUILTIN_TEMPLATES.len());
        assert_eq!(entries[0].kind, "custom");
        assert_eq!(entries[0].name, "My template");
        assert_eq!(entries[0].tags, vec!["Rust"]);
        assert_eq!(entries[0].note_id.as_deref(), Some("note-t1"));
    }
}
