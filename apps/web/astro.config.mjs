// @ts-check
import { defineConfig, svgoOptimizer } from 'astro/config';
import { fileURLToPath } from 'node:url';

import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  vite: {
    plugins: [tailwindcss()],
    resolve: {
      alias: {
        "@data": fileURLToPath(
          new URL("../../data", import.meta.url)
        ),
      },
    },
  },
  experimental: {
    svgOptimizer: svgoOptimizer()
  }
});
