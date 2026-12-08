const { chromium } = require('playwright');
const { spawn } = require('node:child_process');
const path = require('node:path');
const assert = require('node:assert/strict');
const AxeBuilder = require('@axe-core/playwright').default;

const root = path.resolve(__dirname, '..');
const executable = path.join(root, 'rust', 'target', 'release', process.platform === 'win32' ? 'portfolio-server.exe' : 'portfolio-server');
const base = 'http://127.0.0.1:38137';
const server = spawn(executable, [], { cwd: root, env: { ...process.env, PORT: '38137', NEXT_PUBLIC_EMAILJS_SERVICE_ID: '', NEXT_PUBLIC_EMAILJS_TEMPLATE_ID: '', NEXT_PUBLIC_EMAILJS_PUBLIC_KEY: '' }, stdio: 'inherit' });

async function main() {
  for (let i = 0; ; i++) {
    try { await fetch(base); break; } catch (error) {
      if (i === 50) throw error;
      await new Promise(resolve => setTimeout(resolve, 200));
    }
  }
  const browser = await chromium.launch({ headless: true, args: ['--enable-unsafe-swiftshader'], ...(process.env.BROWSER_EXECUTABLE ? { executablePath: process.env.BROWSER_EXECUTABLE } : {}) });
  try {
    for (const width of [390, 1440]) {
      const context = await browser.newContext({ viewport: { width, height: 900 } });
      const page = await context.newPage();
      const errors = [];
      page.on('pageerror', error => errors.push(error.message));
      await page.goto(base, { waitUntil: 'domcontentloaded' });
      await page.waitForFunction(() => performance.getEntriesByType('resource').some(entry => entry.name.endsWith('portfolio_wasm_bg.wasm')));
      await page.locator('#about').scrollIntoViewIfNeeded();
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, `horizontal overflow at ${width}px`);
      if (width === 390) {
        const toggle = page.locator('#mobile-nav-toggle');
        assert.equal(await page.locator('#mobile-nav-drawer').getAttribute('inert'), '');
        await toggle.click();
        await page.waitForFunction(() => document.querySelector('#mobile-nav-toggle').getAttribute('aria-expanded') === 'true');
        assert.equal(await page.locator('#mobile-nav-drawer').getAttribute('inert'), null);
        await page.waitForFunction(() => getComputedStyle(document.querySelector('#mobile-active-label').parentElement).opacity === '0');
        await page.locator('#mobile-nav-drawer [data-nav-target="Skills"]').click();
        await page.waitForFunction(() => document.querySelector('#mobile-nav-toggle').getAttribute('aria-expanded') === 'false');
        await toggle.focus();
        await page.keyboard.press('Enter');
        await page.waitForFunction(() => document.activeElement?.matches('#mobile-nav-drawer [data-nav-target]'), null, { timeout: 6000 });
        await page.keyboard.press('Escape');
        await page.waitForFunction(() => document.querySelector('#mobile-nav-toggle').getAttribute('aria-expanded') === 'false' && document.activeElement?.id === 'mobile-nav-toggle', null, { timeout: 6000 });
      }
      const audit = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).analyze();
      assert.deepEqual(audit.violations.map(v => `${v.id}: ${v.nodes.map(n => n.target.join(' ')).join(', ')}`), [], `Accessibility findings at ${width}px`);
      await context.close();
      assert.deepEqual(errors, [], `browser errors at ${width}px`);
    }
    const reduced = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
    const reducedPage = await reduced.newPage();
    await reducedPage.addInitScript(() => {
      window.rayTimes = [];
      window.scrollOptions = [];
      const scrollIntoView = Element.prototype.scrollIntoView;
      Element.prototype.scrollIntoView = function(options) {
        window.scrollOptions.push(options);
        return scrollIntoView.call(this, options);
      };
      const gl = WebGLRenderingContext.prototype;
      const locations = new WeakSet();
      const getLocation = gl.getUniformLocation;
      const setFloat = gl.uniform1f;
      gl.getUniformLocation = function(program, name) {
        const location = getLocation.call(this, program, name);
        if (name === 'iTime' && location) locations.add(location);
        return location;
      };
      gl.uniform1f = function(location, value) {
        if (location && locations.has(location)) window.rayTimes.push(value);
        return setFloat.call(this, location, value);
      };
    });
    await reducedPage.goto(base, { waitUntil: 'domcontentloaded' });
    await reducedPage.waitForFunction(() => window.rayTimes.length >= 2, null, { timeout: 10000 });
    const rayTimes = await reducedPage.evaluate(() => window.rayTimes.slice(0, 2));
    assert.equal(rayTimes[0], rayTimes[1], 'light rays should stay still with reduced motion');
    await reducedPage.locator('[data-scroll-target="projects"]').click();
    await reducedPage.waitForFunction(() => window.scrollOptions.length > 0);
    assert.equal((await reducedPage.evaluate(() => window.scrollOptions.at(-1))).behavior, 'auto');
    await reducedPage.locator('#tilted-card').scrollIntoViewIfNeeded();
    await reducedPage.locator('#tilted-card').hover();
    assert.equal(await reducedPage.locator('#tilted-card-inner').evaluate(el => getComputedStyle(el).transform), 'none');
    assert.equal(await reducedPage.locator('#tilted-card-glow').evaluate(el => getComputedStyle(el).animationName), 'none');
    await reduced.close();
    const page = await browser.newPage();
    await page.route('**/api/contact', route => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ ok: true, message: 'Test success' }) }));
    await page.goto(base, { waitUntil: 'domcontentloaded' });
    assert.equal(await page.locator('#contact-toast').getAttribute('role'), 'status');
    await page.locator('#contact').scrollIntoViewIfNeeded();
    await page.locator('#name').fill('Test User');
    await page.locator('#email').fill('test@example.com');
    await page.locator('#subject').fill('Test subject');
    await page.locator('#message').fill('This is a test message.');
    await page.locator('#contact-form').evaluate(form => form.requestSubmit());
    await page.waitForFunction(() => document.querySelector('#contact-toast-message').textContent === 'Test success');
    assert.equal(await page.locator('#name').inputValue(), '');
    await page.unroute('**/api/contact');
    await page.route('**/api/contact', route => route.fulfill({ status: 500, contentType: 'application/json', body: JSON.stringify({ ok: false, message: 'Test failure' }) }));
    await page.locator('#name').fill('Test User');
    await page.locator('#email').fill('test@example.com');
    await page.locator('#subject').fill('Test subject');
    await page.locator('#message').fill('This is a test message.');
    await page.locator('#contact-form').evaluate(form => form.requestSubmit());
    await page.waitForFunction(() => document.querySelector('#contact-toast-message').textContent === 'Test failure');
    assert.equal(await page.locator('#name').inputValue(), 'Test User');
    console.log('Desktop and mobile navigation, layout, and mocked contact success and failure passed.');
  } finally { await browser.close(); }
}
main().catch(error => { console.error(error); process.exitCode = 1; }).finally(() => server.kill());
