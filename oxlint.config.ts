import { defineConfig } from 'oxlint';
import solidV2 from 'eslint-plugin-solid/configs/v2';

export default defineConfig({
  jsPlugins: ['eslint-plugin-solid', './lint/no-comments.js'],
  ignorePatterns: ['**/*.gen.*', 'src/api', 'dist'],
  settings: solidV2.settings,
  rules: { ...solidV2.rules, 'plan-trip/no-comments': 'error' },
});
