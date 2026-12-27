// @ts-check
import { defineConfig, svgoOptimizer } from 'astro/config';
import tailwindcss from '@tailwindcss/vite';
import varlockAstroIntegration from '@varlock/astro-integration';
import { bangIndex } from './plugins/bang-index.mjs';
import { validateResultTemplate } from './plugins/result-template.mjs';

export default defineConfig({
  integrations: [varlockAstroIntegration(), validateResultTemplate],
  vite: {
    plugins: [tailwindcss(), bangIndex()],
    worker: { plugins: () => [bangIndex()] },
  },
  experimental: {
    svgOptimizer: svgoOptimizer()
  }
});
