import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { HtmlBasePlugin } from "@11ty/eleventy";

const root = path.dirname(fileURLToPath(import.meta.url));

function versioned(url, file) {
  const hash = createHash("sha256").update(fs.readFileSync(file)).digest("hex").slice(0, 12);
  return `${url}?v=${hash}`;
}

function galleryFiles(bundle) {
  const assets = JSON.parse(fs.readFileSync(path.join(bundle, "assets.json"), "utf8"));
  const required = ["app.wasm", "canvas.css", "host.js", "ferroui_osprey_page.wasm.br"];
  if (!Array.isArray(assets) || assets.some((asset) => typeof asset !== "string" || !/^[a-z0-9][a-z0-9_.-]*$/i.test(asset)) ||
      new Set(assets).size !== assets.length || !required.every((asset) => assets.includes(asset))) {
    throw new Error("The FerroUI gallery bundle has an invalid asset manifest");
  }
  return assets.sort();
}

function addGalleryAssets(config, bundle) {
  const assets = galleryFiles(bundle);
  const fingerprint = createHash("sha256");
  for (const asset of assets) {
    const content = fs.readFileSync(path.join(bundle, asset));
    fingerprint.update(`${asset}:${content.length}:`).update(content);
  }
  const directory = `shadcn/components/assets/${fingerprint.digest("hex").slice(0, 12)}`;
  for (const asset of assets) {
    config.addPassthroughCopy({ [path.join(bundle, asset)]: `${directory}/${asset}` });
  }
  config.addGlobalData("shadcnAssets", { script: `/${directory}/host.js`, style: `/${directory}/canvas.css` });
}

function checkCssBudget() {
  const cssDir = path.join(root, "src", "css");
  let totalLines = 0;
  for (const file of fs.readdirSync(cssDir)) {
    if (!file.endsWith(".css")) continue;
    totalLines += fs.readFileSync(path.join(cssDir, file), "utf8").split("\n").length;
  }
  if (totalLines > 2000) {
    throw new Error(`CSS budget exceeded: ${totalLines} LOC (limit: 2000 LOC)`);
  }
}

const CODE_TOKEN_RE = /((?:#|(?<!:)\/\/)[^\n]*)|(&quot;[^&\n]*?&quot;|"[^"\n]*?")|\b(type|fn|let|match|perform|export|def|case|return|function|const|if|else|true|false|tap|tapAt|expect|picked|letters|valueOf|labels)\b|\b([A-Z][A-Za-z0-9_]*|int|string|bool)\b|\b(\d+(?:\.\d+)?)\b/g;

function highlightCodeHtml(raw) {
  return raw.replace(CODE_TOKEN_RE, (m, cm, str, kw, ty, num) => {
    if (cm) return `<span class="tok-cm">${cm}</span>`;
    if (str) return `<span class="tok-str">${str}</span>`;
    if (kw) return `<span class="tok-kw">${kw}</span>`;
    if (ty) return `<span class="tok-ty">${ty}</span>`;
    if (num) return `<span class="tok-num">${num}</span>`;
    return m;
  });
}

export default function (eleventyConfig) {
  // GitHub Pages serves the site under /osprey-native/; the plugin prefixes every root-relative URL.
  eleventyConfig.addPlugin(HtmlBasePlugin);
  eleventyConfig.on("eleventy.before", () => {
    checkCssBudget();
  });

  eleventyConfig.addTransform("highlightCode", function (content, outputPath) {
    const out = this.page?.outputPath || outputPath || "";
    if (!out.endsWith(".html")) return content;
    return content.replace(/<pre><code([^>]*)>([\s\S]*?)<\/code><\/pre>/g, (_, attrs, inner) =>
      `<pre><code${attrs}>${highlightCodeHtml(inner)}</code></pre>`
    );
  });

  eleventyConfig.addPassthroughCopy({ "src/css": "css" });
  eleventyConfig.addPassthroughCopy({ "src/js": "js" });
  const gallery = process.env.SHADCN_GALLERY_BUNDLE;
  eleventyConfig.addGlobalData("shadcnGallery", Boolean(gallery));
  eleventyConfig.addGlobalData("shadcnRoutes", gallery ? JSON.parse(fs.readFileSync(path.join(gallery, "routes.json"), "utf8")) : []);
  if (gallery) addGalleryAssets(eleventyConfig, gallery);
  // Its brand, screenshots and films live in src/assets.
  eleventyConfig.addPassthroughCopy({ "src/assets": "assets" });
  // Theme Studio's screenshots are its self-test goldens, so the site cannot show a window the tests do not.
  for (const shot of ["2-too-faint", "3-mended"]) {
    eleventyConfig.addPassthroughCopy({ [`../../osprey/examples/theme_studio/goldens/ferroui/macos/${shot}.png`]: `assets/images/theme-studio-${shot}.png` });
  }
  // The /shadcn/ page's proof is the package's own golden screenshots, straight from its tests.
  for (const shot of ["button-light", "select-dark"]) {
    eleventyConfig.addPassthroughCopy({ [`../../osprey/packages/shadcn/tests/oracle/goldens/headless/macos-26-chromium-1248/2x/${shot}.png`]: `assets/images/shadcn-${shot}.png` });
  }

  // [WEBSITE-ASSET-VERSIONS] content-hashed URLs for site-local CSS & JS
  eleventyConfig.addFilter("assetUrl", (relPath) => {
    const clean = relPath.replace(/^\/+/, "");
    const fullPath = path.join(root, "src", clean);
    return versioned(`/${clean}`, fullPath);
  });

  eleventyConfig.addFilter("readableDate", (dateObj) => {
    const d = dateObj instanceof Date ? dateObj : new Date(dateObj);
    return d.toLocaleDateString("en-US", {
      year: "numeric",
      month: "short",
      day: "numeric",
      timeZone: "UTC",
    });
  });

  eleventyConfig.addFilter("isoDate", (dateObj) => {
    const d = dateObj instanceof Date ? dateObj : new Date(dateObj);
    return d.toISOString().slice(0, 10);
  });

  eleventyConfig.addCollection("blog", (collectionApi) =>
    collectionApi
      .getFilteredByTag("blog")
      .sort((a, b) => b.date - a.date)
  );

  return {
    pathPrefix: process.env.PAGES_PATH_PREFIX || "/",
    dir: {
      input: "src",
      output: "_site",
      includes: "_includes",
    },
    templateFormats: ["njk", "md", "html"],
    markdownTemplateEngine: "njk",
    htmlTemplateEngine: "njk",
  };
}
