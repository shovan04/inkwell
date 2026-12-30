import type { BuiltinTemplate } from '../types'

/**
 * Built-in note templates. All content here is original to Inkwell.
 * Template bodies support {{date}}, {{time}}, {{datetime}}, {{title}} and `> # !Instruction` blocks
 * (which are stripped when a note is created from the template).
 */
export const TEMPLATE_CATEGORIES = [
  'Planning',
  'Debugging',
  'Documentation',
  'Learning',
  'Productivity',
  'Brainstorming'
]

export const BUILTIN_TEMPLATES: BuiltinTemplate[] = [
  {
    id: 'feature-plan',
    name: 'Feature plan',
    category: 'Planning',
    description: 'Shape a feature before writing code: problem, goals, approach and open questions.',
    tags: ['planning'],
    status: 'active',
    newTitle: 'Feature plan — {{date}}',
    body: `> # !Instructions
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
`
  },
  {
    id: 'implementation-plan',
    name: 'Implementation plan',
    category: 'Planning',
    description: 'Turn an agreed design into ordered, testable steps.',
    tags: ['planning'],
    status: 'active',
    newTitle: 'Implementation plan — {{date}}',
    body: `## Context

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
`
  },
  {
    id: 'refactoring-plan',
    name: 'Refactoring plan',
    category: 'Planning',
    description: 'Restructure code safely by pinning down behavior that must not change.',
    tags: ['planning'],
    status: 'active',
    newTitle: 'Refactoring plan — {{date}}',
    body: `## Current state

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
`
  },
  {
    id: 'project-brief',
    name: 'Project brief',
    category: 'Planning',
    description: 'A one-page summary of a project that anyone can read.',
    tags: ['project'],
    status: 'active',
    newTitle: 'Project brief — ',
    body: `## Summary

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
`
  },
  {
    id: 'test-plan',
    name: 'Test plan',
    category: 'Planning',
    description: 'Decide what to verify and how before shipping.',
    tags: ['planning'],
    status: 'active',
    newTitle: 'Test plan — ',
    body: `## Scope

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
`
  },
  {
    id: 'bug-report',
    name: 'Bug report',
    category: 'Debugging',
    description: 'Describe a bug reproducibly so it can be fixed without guessing.',
    tags: ['bug'],
    status: 'active',
    newTitle: 'Bug — ',
    body: `## Summary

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
`
  },
  {
    id: 'crash-investigation',
    name: 'Crash investigation',
    category: 'Debugging',
    description: 'Track what you know about a crash: impact, evidence, hypothesis.',
    tags: ['bug'],
    status: 'active',
    newTitle: 'Crash — ',
    body: `## Symptom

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
`
  },
  {
    id: 'troubleshooting-log',
    name: 'Troubleshooting log',
    category: 'Debugging',
    description: 'Keep a log of attempts while debugging so you never try the same thing twice.',
    tags: ['bug'],
    status: 'active',
    newTitle: 'Troubleshooting — ',
    body: `## Problem

## What I tried

| Attempt | Result |
| --- | --- |
| | |

## Root cause

## Fix

## Prevention

- [ ] Add a test or check
`
  },
  {
    id: 'adr',
    name: 'Architecture decision record',
    category: 'Documentation',
    description: 'Record a technical decision, its context and its consequences.',
    tags: ['architecture'],
    status: 'completed',
    newTitle: 'ADR — ',
    body: `## Status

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
`
  },
  {
    id: 'meeting-notes',
    name: 'Meeting notes',
    category: 'Documentation',
    description: 'Agenda, decisions and action items in one place.',
    tags: ['meeting'],
    status: 'none',
    newTitle: 'Meeting — {{date}}',
    body: `**Date:** {{date}}  
**Attendees:** 

## Agenda

1. 

## Decisions

- 

## Action items

- [ ] Owner — task (due )
`
  },
  {
    id: 'runbook',
    name: 'Runbook',
    category: 'Documentation',
    description: 'Step-by-step operational instructions for a repeatable procedure.',
    tags: ['ops'],
    status: 'none',
    newTitle: 'Runbook — ',
    body: `## Purpose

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
`
  },
  {
    id: 'concept-deep-dive',
    name: 'Concept deep dive',
    category: 'Learning',
    description: 'Explain a concept to yourself until the gaps show.',
    tags: ['learning'],
    status: 'active',
    newTitle: 'Concept — ',
    body: `## In one sentence

Explain the concept as simply as possible.

## Why it matters

## How it works

## Example

\`\`\`
code or concrete example
\`\`\`

## Trade-offs and limits

- 

## Questions I still have

- [ ] 
`
  },
  {
    id: 'codebase-exploration',
    name: 'Codebase exploration',
    category: 'Learning',
    description: 'Map an unfamiliar codebase from entry points to data flow.',
    tags: ['learning'],
    status: 'active',
    newTitle: 'Explore — ',
    body: `## Goal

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
`
  },
  {
    id: 'reading-notes',
    name: 'Reading notes',
    category: 'Learning',
    description: 'Capture the big idea, quotes and applications from something you read.',
    tags: ['reading'],
    status: 'none',
    newTitle: 'Reading notes — ',
    body: `**Source:** 
**Author:** 
**Finished:** {{date}}

## Big idea

## Notes

- 

## Quotes

> 

## How I will use this

- 
`
  },
  {
    id: 'daily-report',
    name: 'Daily report',
    category: 'Productivity',
    description: 'A short end-of-day wrap-up: done, in progress, blockers, tomorrow.',
    tags: ['report'],
    status: 'active',
    newTitle: 'Daily report — {{date}}',
    body: `## Done today

- 

## In progress

- 

## Blockers

- 

## Plan for tomorrow

- [ ] 
`
  },
  {
    id: 'weekly-review',
    name: 'Weekly review',
    category: 'Productivity',
    description: 'Reflect on the week and pick the focus for the next one.',
    tags: ['review'],
    status: 'active',
    newTitle: 'Weekly review — {{date}}',
    body: `## Wins

- 

## What moved forward

- 

## What stalled

- 

## Lessons

- 

## Focus for next week

- [ ] 
`
  },
  {
    id: 'chore',
    name: 'Chore',
    category: 'Productivity',
    description: 'A small maintenance task with a clear definition of done.',
    tags: ['chore'],
    status: 'active',
    newTitle: 'Chore — ',
    body: `## Task

## Definition of done

- [ ] 

## Notes

`
  },
  {
    id: 'idea',
    name: 'Idea',
    category: 'Brainstorming',
    description: 'Capture a spark and give it one tiny next step.',
    tags: ['idea'],
    status: 'active',
    newTitle: 'Idea — ',
    body: `## The idea

## Why it could be great

## What would have to be true

## Tiny next step

- [ ] 
`
  },
  {
    id: 'options-comparison',
    name: 'Options comparison',
    category: 'Brainstorming',
    description: 'Lay out the options against criteria before choosing.',
    tags: ['decision'],
    status: 'active',
    newTitle: 'Decision — ',
    body: `## Decision to make

## Options

| Option | Pros | Cons | Effort |
| --- | --- | --- | --- |
| A | | | |
| B | | | |

## Criteria

- 

## Verdict

- 
`
  }
]
