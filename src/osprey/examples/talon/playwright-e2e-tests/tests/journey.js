// Implements [UI-MACHINE-SELF-TEST] in the browser: the steps of an app's self-test.json, the same
// file the SwiftUI, iOS and Android hosts play, acted out in real Chromium. Every step finds what
// it acts on by accessible role and name, as a screen reader would; a `shot` compares the page
// with its committed golden.
const { readFileSync } = require('node:fs');
const { expect, test } = require('@playwright/test');
const { tracked } = require('../web-client');

/** The steps of `file` as { verb, words }, refusing anything but one verb a step. */
function steps(file) {
  const script = JSON.parse(readFileSync(file, 'utf8'));
  return script.steps.map((step) => {
    const entries = Object.entries(step);
    if (entries.length !== 1) throw new Error(`A step is one verb: ${JSON.stringify(step)}`);
    const [verb, value] = entries[0];
    return { verb, words: Array.isArray(value) ? value : [value] };
  });
}

function shown(page, words) {
  return page.getByText(words).filter({ visible: true });
}

/** What a person presses to invoke `words`: a button or tab of that name, or a notice that says it. */
function invocable(page, words) {
  return page.getByRole('button', { name: words, exact: true })
    .or(page.getByRole('tab', { name: words, exact: true }))
    .or(page.getByRole('alert').filter({ hasText: words }))
    .filter({ visible: true }).first();
}

/** The picker named `picker`'s option for `words`: its label, an owner after ` · `, or its key. */
async function chooseIn(page, picker, words) {
  const select = page.getByRole('combobox', { name: picker, exact: true });
  const value = await select.evaluate((element, wanted) => {
    const options = [...element.options];
    const hit = options.find((o) => o.label === wanted || o.label.endsWith(` · ${wanted}`) || o.value === wanted)
      ?? options.find((o) => o.label.includes(wanted));
    return hit?.value ?? null;
  }, words);
  if (value === null) throw new Error(`nothing named "${picker}" offers "${words}"`);
  await select.selectOption(value);
}

/** Types `words` into the field `label` and returns once the host has answered the edit, as the app
 * suites' `type` sends it at once. The client sends a field's draft 160ms after the last keystroke;
 * a click landing before the host answered it was dropped, so `Confirm deposit` never pressed (#18).
 * A draft pauses no control (Nimblesite/osprey#491), so no `busy` brackets it: the host's next
 * rendered frame is its answer. */
async function typeInto(page, label, words) {
  // Wrapped: a handle to a bare promise would wait for it before the fill that settles it.
  const answer = await page.evaluateHandle(() => ({
    settled: new Promise((resolve) => {
      const heard = (event) => {
        if (event.data?.type !== 'render') return;
        window.removeEventListener('message', heard);
        resolve();
      };
      window.addEventListener('message', heard);
    }),
  }));
  await page.getByRole('textbox', { name: label, exact: true }).fill(words);
  await page.evaluate((pending) => pending.settled, answer);
  await answer.dispose();
}

const ACTS = new Set(['invoke', 'type', 'choose']);

const VERBS = {
  wait: async (page, [words]) => {
    try {
      await expect(shown(page, words).first()).toBeVisible();
    } catch (error) {
      // What the view shows instead, as the app suites' `# not shown:` lines do ([UI-MACHINE-SELF-TEST]).
      const showing = (await page.locator('#osprey-root').innerText()).split('\n').filter(Boolean).join('|');
      throw new Error(`not shown: ${words}; the view shows ${showing}`, { cause: error });
    }
  },
  gone: async (page, [words]) => expect(shown(page, words)).toHaveCount(0),
  invoke: async (page, [words]) => invocable(page, words).click(),
  type: async (page, [label, words]) => typeInto(page, label, words),
  choose: async (page, words) => (words.length === 2
    ? chooseIn(page, words[0], words[1])
    : page.getByRole('tab', { name: words[0], exact: true }).click()),
  shot: async (page, [name]) => expect(page).toHaveScreenshot(`${name}.png`, { fullPage: true, animations: 'disabled' }),
};

/** Plays every step of `file` on `page`, naming the failing step. */
async function play(page, file) {
  const idle = tracked(page);
  for (const [index, { verb, words }] of steps(file).entries()) {
    const act = VERBS[verb];
    if (!act) throw new Error(`Unknown step ${verb}`);
    await test.step(`${index + 1} ${verb} ${words.join(' · ')}`, async () => {
      if (ACTS.has(verb)) await idle();
      await act(page, words);
    });
  }
}

module.exports = { play, steps };
