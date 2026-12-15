// Runtime evidence steps. Each step acts like a user, then asserts what the user sees.
// The runner screenshots the page after every step, pass or fail.
import { expect } from "@playwright/test";

export const steps = [
  {
    name: "おすすめを表示する",
    run: async (page, baseUrl) => {
      await page.goto(baseUrl);
      await expect(page.getByRole("heading", { name: "あなたへのおすすめ" })).toBeVisible();
      await expect(page.locator(".rec-live")).toHaveText(/^1 \/ \d+ ページ$/);
    },
  },
  {
    name: "2ページ目に送る",
    run: async (page) => {
      await page.getByRole("button", { name: "2ページ目" }).click();
      await expect(page.locator(".rec-live")).toHaveText(/^2 \/ \d+ ページ$/);
      await expect(page.getByRole("button", { name: "2ページ目" })).toHaveAttribute("aria-current", "true");
    },
  },
  {
    name: "お気に入りに残す",
    run: async (page) => {
      const heart = page.locator(".travel-card-heart").first();
      await heart.click();
      await expect(heart).toHaveAttribute("aria-pressed", "true");
      await expect(heart).toHaveAttribute("aria-label", "お気に入りから外す");
    },
  },
];
