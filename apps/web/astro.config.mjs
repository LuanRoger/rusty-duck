// @ts-check
import { defineConfig, fontProviders, svgoOptimizer } from 'astro/config';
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
  fonts: [{
    provider: fontProviders.fontsource(),
    name: "Pixelify Sans",
    cssVariable: "--font-pixelify",
    weights: [500, 700],
  },
  {
    provider: fontProviders.fontsource(),
    name: "Space Grotesk",
    cssVariable: "--font-space",
    weights: ["400 700"],
  },
  {
    provider: fontProviders.fontsource(),
    name: "Geist Mono",
    cssVariable: "--font-geist-mono",
    weights: ["400 600"],
  }],
  experimental: {
    svgOptimizer: svgoOptimizer()
  }
});
