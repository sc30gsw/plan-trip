---
name: pr-evidence
description: "Attach verification evidence to a PR: CI gate results and logs, TLA+ state charts, and runtime screenshots and video. Use when you open a PR, push new commits to one, or are asked to show that a change works."
---

# PR evidence

The PR's `## Verification` section is generated, never hand-written. It lets a reviewer judge the change from results, not claims.

## Run

After the PR exists and its branch is pushed:

```sh
node scripts/pr-evidence/main.mjs --publish
```

- It runs `scripts/ci.sh` (every gate, with per-gate logs), draws a chart for each `spec/tla/*.chart.cfg`, and runs the e2e suite (`tests/*.e2e.ts`) with video, keeping each test's video and last screenshot.
- `--publish` pushes the files to the `pr-evidence` branch under `<branch>/<short sha>/` and writes the section into the open PR for the current branch, between `<!-- pr-evidence:start -->` and `<!-- pr-evidence:end -->`. Re-runs replace that block. `--pr N` names the PR.
- Without `--publish`, it writes `.pr-evidence/summary.md` only. Use that to look before you publish.
- `--only gates,charts,runtime` limits the run. Publish a partial run only when the PR body says which part was left out and why.
- Exit 1 means a check did not pass. Publish anyway. Never edit the generated section, rerun until green, or drop a failing row.

Needs `npm install`, the tools listed at the top of `scripts/ci.sh`, `TLA2TOOLS_JAR` (or `spec/tla/tla2tools.jar`), and the pstack plugin for charts. A missing tool shows as `⚠️ 未実行`. Install it and rerun rather than publish that row, unless it cannot be installed here; then say so in the PR.

## Extend

- New user-visible behavior: add an e2e test under `tests/` (read `.agents/skills/e2e/SKILL.md` first). End its describe with `test.afterEach(({ app }) => app.screenshot('end'))` so the PR shows the final screen.
- New TLA+ model `X.tla`: add `spec/tla/X.chart.cfg` with bounds small enough for the statechart budget (500 states), and `spec/tla/X.view.ts` with plain-language labels. The statechart skill documents the view format.
- New gate: add a `step` line to `scripts/ci.sh`. CI and this report pick it up.
- After adding a test, break the behavior it checks on purpose and confirm the row reads `❌ 失敗`.
