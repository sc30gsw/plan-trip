import { test as base } from '@e2e-dev/web';
import { expect } from 'e2e';

const test = base.extend({
  card: async ({ screen }, use) => {
    await use((title: string) =>
      screen.getByRole('article').filter({ has: screen.getByRole('link', title) }),
    );
  },
});

test.describe('recommendation favorites', { tags: ['recommendation'] }, () => {
  test.beforeEach(async ({ app }) => {
    await app.open('/');
  });

  test.afterEach(async ({ app }) => {
    await app.screenshot('end');
  });

  const labels = { save: 'お気に入りに残す', saved: 'お気に入りから外す' };
  const first = '金沢の庭と湯';
  const second = '直島を歩いて帰る';

  test('saves the second card shown as a favorite', async ({ card }) => {
    await card(second).getByRole('button', labels.save).waitFor();

    await card(second).getByRole('button', labels.save).tap();

    await expect(card(second).getByRole('button', labels.saved)).toHaveAttribute('aria-pressed', 'true');
    await expect(card(first).getByRole('button', labels.save)).toHaveAttribute('aria-pressed', 'false');
  });

  test('removes the second card shown from favorites', async ({ card }) => {
    await card(first).getByRole('button', labels.save).tap();
    await card(second).getByRole('button', labels.save).tap();
    await card(second).getByRole('button', labels.saved).waitFor();

    await card(second).getByRole('button', labels.saved).tap();

    await expect(card(second).getByRole('button', labels.save)).toHaveAttribute('aria-pressed', 'false');
    await expect(card(first).getByRole('button', labels.saved)).toHaveAttribute('aria-pressed', 'true');
  });
});
