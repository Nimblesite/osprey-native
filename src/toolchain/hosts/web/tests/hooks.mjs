// The loader hooks tests/resolve.mjs registers.
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { transform } from "esbuild";

export async function resolve(specifier, context, next) {
  try {
    return await next(specifier, context);
  } catch (error) {
    if (error?.code !== "ERR_MODULE_NOT_FOUND" || !specifier.startsWith(".")) throw error;
    return next(`${specifier.replace(/\.js$/, "")}.ts`, context);
  }
}

// The host's own sources Node strips itself, line for line, so coverage counts them exactly.
const OWN = new URL("../src/", import.meta.url).href;

export async function load(url, context, next) {
  if (!url.startsWith("file:") || url.startsWith(OWN) || !new URL(url).pathname.endsWith(".ts")) return next(url, context);
  const file = fileURLToPath(url);
  const { code } = await transform(await readFile(file, "utf8"), {
    loader: "ts", format: "esm", target: "es2022", sourcemap: "inline", sourcefile: file,
  });
  return { format: "module", source: code, shortCircuit: true };
}
