import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import path from 'node:path';
import { defineConfig } from 'vitest/config';

const apiOrigin = process.env.RUST_API_ORIGIN ?? 'http://127.0.0.1:3001';
const root = path.resolve(import.meta.dirname);

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      '@ros/ui': path.resolve(root, '../../packages/ui/src'),
      '@ros/shared': path.resolve(root, '../../packages/shared/src'),
    },
  },
  server: {
    port: 5174,
    proxy: { '/api': apiOrigin },
  },
  preview: {
    proxy: { '/api': apiOrigin },
  },
  test: {
    environment: 'happy-dom',
    include: ['src/**/*.test.{ts,tsx}'],
    setupFiles: ['./test/setup.ts'],
  },
});
