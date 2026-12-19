type Vars = {
  version: number;
  pc: Record<string, "idle" | "editing">;
  base: Record<string, number>;
};

const editing = (v: Vars) => Object.keys(v.pc).filter((e) => v.pc[e] === "editing");

export const title = "楽観ロック: 同時編集の状態遷移";

export const state = (v: Vars) => {
  const now = editing(v);
  if (now.length === 0) return "誰も編集していない";
  return now.some((e) => v.base[e] !== v.version) ? "古い版で編集中の人がいる" : "編集中の人は全員最新版";
};

export const step = (action: string) => {
  if (action.startsWith("Read")) return "誰かが最新版を読み込む";
  if (action.startsWith("Accept")) return "更新が受理され version が進む";
  if (action.startsWith("Reject")) return "古い版での更新が拒否される";
  return action;
};
