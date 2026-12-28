// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
// French / English parity: every dictionary has the same keys in both
// languages, and every key the page or the scripts use exists in both.
// Run: node --test tests/

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const ui = (f) => readFileSync(join(root, "ui", f), "utf8");

// Returns the object literal assigned to `const <name> = { ... }` in `src`.
function literal(src, name) {
  const start = src.indexOf(`const ${name} = {`);
  assert.ok(start >= 0, `const ${name} not found`);
  let i = src.indexOf("{", start);
  const from = i;
  let depth = 0;
  let quote = null;
  for (; i < src.length; i++) {
    const c = src[i];
    if (quote) {
      if (c === "\\") i++;
      else if (c === quote) quote = null;
      continue;
    }
    if (c === '"' || c === "'" || c === "`") quote = c;
    else if (c === "{") depth++;
    else if (c === "}" && --depth === 0) break;
  }
  return new Function(`return (${src.slice(from, i + 1)});`)();
}

const DICTS = {
  SUITE_I18N: literal(ui("app.js"), "SUITE_I18N"),
  "support-crypto I18N": literal(ui("support-crypto.js"), "I18N"),
  NOTE_LABELS: literal(ui("support-crypto.js"), "NOTE_LABELS"),
};

const keys = (o) => Object.keys(o).sort();
const all = (lang) => new Set(Object.values(DICTS).flatMap((d) => Object.keys(d[lang])));

test("each dictionary has the same keys in fr and en", () => {
  for (const [name, d] of Object.entries(DICTS)) {
    assert.deepEqual(keys(d), ["en", "fr"], `${name}: languages`);
    assert.deepEqual(keys(d.en), keys(d.fr), `${name}: fr/en keys differ`);
    for (const lang of ["fr", "en"]) {
      for (const [k, v] of Object.entries(d[lang])) {
        assert.ok(typeof v === "string" && v.trim() !== "", `${name}.${lang}.${k} is empty`);
      }
    }
  }
});

test("every key used in index.html exists in both languages", () => {
  const html = ui("index.html");
  const used = [...html.matchAll(/data-i18n(?:-placeholder|-title|-aria|-alt)?="([^"]+)"/g)].map((m) => m[1]);
  assert.ok(used.length > 40);
  for (const lang of ["fr", "en"]) {
    const have = all(lang);
    const missing = [...new Set(used)].filter((k) => !have.has(k));
    assert.deepEqual(missing, [], `index.html keys missing in ${lang}`);
  }
});

test("every t()/fmt() key used by a script exists in its dictionary", () => {
  const files = {
    "app.js": DICTS.SUITE_I18N,
    "support-crypto.js": DICTS["support-crypto I18N"],
  };
  for (const [file, d] of Object.entries(files)) {
    const used = [...ui(file).matchAll(/\b(?:t|fmt)\(\s*"([A-Za-z0-9_]+)"/g)].map((m) => m[1]);
    for (const lang of ["fr", "en"]) {
      const missing = [...new Set(used)].filter((k) => !(k in d[lang]));
      assert.deepEqual(missing, [], `${file}: keys missing in ${lang}`);
    }
  }
});

test("legal documents exist in both languages", () => {
  for (const doc of ["terms", "privacy", "mentions", "notices"]) {
    for (const lang of ["fr", "en"]) {
      assert.ok(existsSync(join(root, "ui", "legal", `${doc}.${lang}.md`)), `${doc}.${lang}.md`);
    }
  }
});

test("title bar shows the app name and its version, without the old brand", () => {
  const html = ui("index.html");
  const brand = html.match(/<div [^>]*id="hubBrand">[\s\S]*?<\/div>/)[0];
  assert.doesNotMatch(brand, /Mr-Aurevo|\bMX\b/);
  assert.match(brand, /class="hub-tool-name">PixClean</);
  assert.match(brand, /id="hubVersion"><\/span>/);
  assert.match(ui("hub-chrome.js"), /api\.get_version\(\)/);
});

test("hidden elements stay hidden and cut file names keep a tooltip", () => {
  assert.match(ui("styles.css"), /^\[hidden\] \{ display: none !important; \}/m);
  assert.match(ui("app.js"), /class="card-name" title="\$\{escapeHtml\(it\.name\)\}"/);
  assert.match(ui("app.js"), /\$\("metaName"\)\.title = it\.name/);
});
