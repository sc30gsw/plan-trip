import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";

const root = path.resolve(import.meta.dirname, "../..");
const EVIDENCE_BRANCH = "pr-evidence";
const START = "<!-- pr-evidence:start -->";
const END = "<!-- pr-evidence:end -->";
const BODY_LIMIT = 60000;
const LOG_TAIL = 30;
const MARK = { pass: "✅ 成功", fail: "❌ 失敗", missing: "⚠️ 未実行" };

const { values: args } = parseArgs({
  options: {
    only: { type: "string", default: "gates,charts,runtime" },
    out: { type: "string", default: path.join(root, ".pr-evidence") },
    publish: { type: "boolean", default: false },
    pr: { type: "string" },
  },
});
const kinds = new Set(args.only.split(","));
const out = path.resolve(args.out);
fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(out, { recursive: true });

const git = (...a) => spawnSync("git", a, { cwd: root, encoding: "utf8" }).stdout.trim();
const run = (cmd, a, opts = {}) =>
  new Promise((resolve) => {
    const child = spawn(cmd, a, { cwd: root, stdio: "inherit", ...opts });
    child.on("error", () => resolve(127));
    child.on("exit", (code) => resolve(code ?? 1));
  });

const checks = [];
const charts = [];

if (kinds.has("gates")) await collectGates();
if (kinds.has("charts")) await collectCharts();
if (kinds.has("runtime")) await collectRuntime();

const head = { sha: git("rev-parse", "HEAD"), branch: git("rev-parse", "--abbrev-ref", "HEAD") };
fs.writeFileSync(path.join(out, "summary.md"), render((rel) => rel));
console.log(`\nWrote ${path.join(out, "summary.md")}`);
if (args.publish) await publish();
process.exit(checks.some((c) => c.outcome !== "pass") ? 1 : 0);

async function collectGates() {
  const dir = path.join(out, "gates");
  await run("sh", ["scripts/ci.sh"], { env: { ...process.env, CI_LOG_DIR: dir } });
  for (const line of fs.readFileSync(path.join(dir, "status.tsv"), "utf8").split("\n").filter(Boolean)) {
    const [name, code, seconds] = line.split("\t");
    checks.push({ section: "CI ゲート", name, outcome: outcomeOf(Number(code)), seconds, log: `gates/${name}.log` });
  }
}

async function collectCharts() {
  const statechart = findStatechart();
  const jar = process.env.TLA2TOOLS_JAR ?? path.join(root, "spec/tla/tla2tools.jar");
  const tla = path.join(root, "spec/tla");
  for (const cfg of fs.readdirSync(tla).filter((f) => f.endsWith(".chart.cfg"))) {
    const module = cfg.slice(0, -".chart.cfg".length);
    const rel = `charts/${module}`;
    const missing = !statechart ? "pstack の statechart スクリプト" : !fs.existsSync(jar) ? "tla2tools.jar" : null;
    if (missing) {
      checks.push({ section: "状態遷移図", name: module, outcome: "missing", detail: `${missing} が見つからない` });
      continue;
    }
    const view = path.join(tla, `${module}.view.ts`);
    const code = await run(
      statechart,
      [`spec/tla/${module}.tla`, "--config", `spec/tla/${cfg}`, ...(fs.existsSync(view) ? ["--view", view] : []), "--out", path.join(out, rel)],
      { env: { ...process.env, TLA2TOOLS: jar } },
    );
    checks.push({ section: "状態遷移図", name: module, outcome: outcomeOf(code), log: `${rel}/report.md` });
    charts.push({ module, rel });
  }
}

function findStatechart() {
  if (process.env.STATECHART) return process.env.STATECHART;
  const cache = path.join(os.homedir(), ".claude/plugins/cache");
  const found = [];
  for (const market of fs.existsSync(cache) ? fs.readdirSync(cache) : []) {
    const versions = path.join(cache, market, "pstack");
    for (const v of fs.existsSync(versions) ? fs.readdirSync(versions) : []) {
      const script = path.join(versions, v, "skills/statechart/scripts/statechart");
      if (fs.existsSync(script)) found.push({ v, script });
    }
  }
  found.sort((a, b) => a.v.localeCompare(b.v, undefined, { numeric: true }));
  return found.at(-1)?.script;
}

async function collectRuntime() {
  const dir = path.join(out, "runtime");
  fs.mkdirSync(dir, { recursive: true });
  const report = path.join(root, ".e2e/report.json");
  fs.rmSync(report, { force: true });
  await run(path.join(root, "node_modules/.bin/e2e"), ["run", "--video", "on", "--retries", "0"], {
    stdio: ["ignore", fs.openSync(path.join(dir, "e2e.log"), "w"), "inherit"],
  });
  if (!fs.existsSync(report)) {
    checks.push({ section: "e2e", name: "実行", outcome: "fail", detail: "e2e が report.json を書かなかった", log: "runtime/e2e.log" });
    return;
  }
  const { run: result } = JSON.parse(fs.readFileSync(report, "utf8"));
  for (const [i, test] of result.results.entries()) {
    const attempt = test.attempts.at(-1);
    const keep = (kind, ext) => {
      const artifact = attempt?.artifacts?.findLast((a) => a.kind === kind);
      if (!artifact) return undefined;
      const rel = `runtime/${String(i + 1).padStart(2, "0")}.${ext}`;
      fs.copyFileSync(path.join(root, ".e2e/results", artifact.path), path.join(out, rel));
      return rel;
    };
    const error = test.error ?? attempt?.error;
    checks.push({
      section: "e2e",
      name: `${test.file} > ${test.titlePath.join(" > ")}`,
      outcome: test.status === "passed" ? "pass" : test.status === "skipped" ? "missing" : "fail",
      seconds: attempt ? String(Math.round(attempt.durationMs / 1000)) : undefined,
      detail: error ? [error.code, error.message].filter(Boolean).join(": ").split("\n")[0] : undefined,
      image: keep("screenshot", "png"),
      video: keep("video", "webm"),
      log: test.status === "passed" ? undefined : "runtime/e2e.log",
    });
  }
}

function outcomeOf(code) {
  return code === 0 ? "pass" : code === 127 ? "missing" : "fail";
}

function render(url, withLogs = true) {
  const lines = [START, "## Verification", ""];
  lines.push(
    `\`node scripts/pr-evidence/main.mjs\` をコミット \`${head.sha.slice(0, 7)}\` で実行した結果（${new Date().toISOString().slice(0, 16).replace("T", " ")} UTC）。`,
    "",
    "| 区分 | 検証 | 結果 | 秒 | 補足 |",
    "| --- | --- | --- | --- | --- |",
  );
  for (const c of checks) lines.push(`| ${c.section} | ${c.name} | ${MARK[c.outcome]} | ${c.seconds ?? ""} | ${(c.detail ?? "").replaceAll("|", "\\|")} |`);

  for (const chart of charts) {
    const mmd = path.join(out, chart.rel, "chart.mmd");
    lines.push("", `### 状態遷移図: ${chart.module}`, "");
    if (fs.existsSync(mmd)) lines.push("```mermaid", fs.readFileSync(mmd, "utf8").trim(), "```");
    lines.push("", "<details><summary>TLC の結果</summary>", "", readText(path.join(out, chart.rel, "report.md")), "", "</details>");
  }

  const shots = checks.filter((c) => c.image || c.video);
  if (shots.length) {
    lines.push("", "### e2e の画面と録画", "");
    for (const [i, c] of shots.entries()) {
      lines.push(`**${i + 1}. ${c.name}**（${MARK[c.outcome]}）`, "");
      if (c.image) lines.push(`<img src="${url(c.image)}" width="640">`, "");
      if (c.video) lines.push(`[録画（webm）](${url(c.video)})`, "");
    }
  }

  const logs = checks.filter((c) => c.log && fs.existsSync(path.join(out, c.log)));
  if (logs.length) {
    lines.push("", "### ログ（末尾）", "");
    for (const c of logs) {
      const body = withLogs ? tail(path.join(out, c.log)) : `[全文](${url(c.log)})`;
      lines.push(`<details><summary>${c.section}: ${c.name}（${MARK[c.outcome]}）</summary>`, "", withLogs ? "```text" : "", body, withLogs ? "```" : "", "", "</details>");
    }
  }
  lines.push("", END);
  const md = lines.join("\n");
  return md.length > BODY_LIMIT && withLogs ? render(url, false) : md;
}

function readText(file) {
  return fs.existsSync(file) ? fs.readFileSync(file, "utf8").trim() : "（出力なし）";
}
function tail(file) {
  return readText(file).split("\n").slice(-LOG_TAIL).join("\n").replaceAll("```", "'''");
}

async function publish() {
  const remote = git("remote", "get-url", "origin");
  const [owner, repo] = remote.replace(/\.git$/, "").split(/[/:]/).slice(-2);
  const prefix = `${head.branch}/${head.sha.slice(0, 7)}`;
  let commit;
  for (let attempt = 1; attempt <= 3 && !commit; attempt++) commit = commitEvidence(prefix);
  if (!commit) throw new Error(`${EVIDENCE_BRANCH} ブランチへの push に失敗した`);
  const raw = (rel) => `https://raw.githubusercontent.com/${owner}/${repo}/${commit}/${prefix}/${rel}`;
  const section = render(raw);
  fs.writeFileSync(path.join(out, "summary.published.md"), section);
  console.log(`Published evidence: https://github.com/${owner}/${repo}/tree/${commit}/${prefix}`);

  const pr = args.pr ?? gh(`repos/${owner}/${repo}/pulls?head=${owner}:${head.branch}&state=open`, ".[0].number");
  if (!pr) {
    console.log(`No open PR for ${head.branch}. Put ${path.join(out, "summary.published.md")} in the PR body.`);
    return;
  }
  const body = gh(`repos/${owner}/${repo}/pulls/${pr}`, ".body // \"\"");
  const block = new RegExp(`${START}[\\s\\S]*?${END}`);
  const next = block.test(body) ? body.replace(block, () => section) : `${body.trimEnd()}\n\n${section}\n`;
  const input = path.join(out, "patch.json");
  fs.writeFileSync(input, JSON.stringify({ body: next }));
  const patched = spawnSync("gh", ["api", "-X", "PATCH", `repos/${owner}/${repo}/pulls/${pr}`, "--input", input, "--jq", ".html_url"], { encoding: "utf8" });
  if (patched.status !== 0) throw new Error(patched.stderr);
  console.log(`Updated ${patched.stdout.trim()}`);
}

function gh(endpoint, jq) {
  const r = spawnSync("gh", ["api", endpoint, "--jq", jq], { encoding: "utf8" });
  if (r.status !== 0) throw new Error(r.stderr);
  return r.stdout.trim();
}

function commitEvidence(prefix) {
  const fetched = spawnSync("git", ["fetch", "-q", "origin", EVIDENCE_BRANCH], { cwd: root }).status === 0;
  const parent = fetched ? git("rev-parse", "FETCH_HEAD") : null;
  const index = path.join(os.tmpdir(), `pr-evidence-index-${process.pid}`);
  const env = { ...process.env, GIT_INDEX_FILE: index };
  const g = (...a) => {
    const r = spawnSync("git", a, { cwd: root, env, encoding: "utf8" });
    if (r.status !== 0) throw new Error(`git ${a.join(" ")}: ${r.stderr}`);
    return r.stdout.trim();
  };
  fs.rmSync(index, { force: true });
  if (parent) g("read-tree", parent);
  g("rm", "-r", "-q", "--cached", "--ignore-unmatch", "--", prefix);
  for (const file of fs.readdirSync(out, { recursive: true })) {
    const full = path.join(out, file);
    if (!fs.statSync(full).isFile() || file === "patch.json") continue;
    g("update-index", "--add", "--cacheinfo", `100644,${g("hash-object", "-w", full)},${prefix}/${file}`);
  }
  const tree = g("write-tree");
  fs.rmSync(index, { force: true });
  const commit = g("commit-tree", tree, ...(parent ? ["-p", parent] : []), "-m", `evidence: ${prefix}`);
  return spawnSync("git", ["push", "-q", "origin", `${commit}:refs/heads/${EVIDENCE_BRANCH}`], { cwd: root, stdio: "inherit" }).status === 0
    ? commit
    : null;
}
