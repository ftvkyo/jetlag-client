import { defineConfig } from "vite";

export default defineConfig({
  base: "./",                      // relative asset URLs, so dist/ works from any subpath
  build: {
    target: "es2022",
    outDir: "dist",
  },
  optimizeDeps: {
    exclude: ["rust_clay"],        // only needed if rust_clay is linked and contains wasm/JS that Vite's pre-bundler mangles
  },
  server: {
    fs: { allow: [".."] },         // lets the dev server read a linked ../rust_clay outside the project root
  },
});