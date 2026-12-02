// Spelar igenom alla banor via spelets egen logik och kontrollerar styrningen.
// Kör: node lyktbararen/test/play.js   (THREE_DIR=<node_modules/three> för att köra utan internet)
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');

(async () => {
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push('pageerror: ' + e.message));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
  if (process.env.THREE_DIR) {
    await page.route('https://cdn.jsdelivr.net/npm/three@0.160.0/**', (r) => r.fulfill({
      status: 200, contentType: 'application/javascript',
      body: fs.readFileSync(path.join(process.env.THREE_DIR, r.request().url().split('three@0.160.0/')[1])),
    }));
  }
  await page.goto('file://' + path.resolve(__dirname, '../index.html'));
  await page.waitForFunction(() => window.__lyktBooted, null, { timeout: 60000 });

  const result = await page.evaluate(() => {
    const L = window.__lykt, { GAME, WORLD, PLAYER, INPUT, THREE } = L;
    const log = [];
    const V = (c, r) => new THREE.Vector3(c, 0, r);
    const until = (cond, max, what) => { for (let i = 0; i < max; i++) { if (cond()) return; L.step(1); } throw new Error(`timeout: ${what} at ${PLAYER.pos.x.toFixed(2)},${PLAYER.pos.z.toFixed(2)}`); };
    const idle = () => !INPUT.state.path && !INPUT.state.direct;
    const walk = (c, r) => { GAME.walkTo(V(c, r)); until(idle, 3000, `walk ${c},${r}`); L.step(3); };
    const light = (i) => { const p = WORLD.pillars[i]; if (!GAME.clickTarget(p)) throw new Error('cannot reach pillar ' + i); until(() => p.lit, 3000, 'pillar ' + i); };
    const push = () => { if (!GAME.interact()) throw new Error(`push failed at ${PLAYER.pos.x.toFixed(2)},${PLAYER.pos.z.toFixed(2)}`); L.step(15); };
    const enter = () => {
      const P = WORLD.portal; until(() => P.open > 0.99, 400, 'portal open');
      GAME.walkTo(V(P.c, P.r)); until(() => GAME.state !== 'play', 3000, 'enter portal');
      log.push(`bana ${GAME.levelIndex + 1} klarad`);
    };
    const dock = (p, x) => until(() => p.pos.x === x && p.prev.x === x, 2000, 'platform at ' + x);

    // Styrning: W går bort från kameran (uppåt på skärmen), och man kan inte gå över kanten
    GAME.begin(0);
    const z0 = PLAYER.pos.clone(); INPUT.keys.add('up'); L.step(10); INPUT.keys.clear();
    if (!(PLAYER.pos.x < z0.x && PLAYER.pos.z < z0.z)) throw new Error('W does not move up the screen');
    INPUT.keys.add('left'); L.step(300); INPUT.keys.clear();
    if (!WORLD.isWalkablePoint(PLAYER.pos.x, PLAYER.pos.z)) throw new Error('walked off the edge');
    log.push('styrning ok');

    GAME.begin(0);
    for (let i = 0; i < 3; i++) light(i);
    enter();

    GAME.begin(1);
    light(0); light(1);
    if (WORLD.isWalkableCell(16, 10)) throw new Error('hidden bridge should be down');
    // knuffa genom att gå in i blocket med en enda diagonal tangent
    walk(9, 8); INPUT.keys.add('right'); L.step(25); INPUT.keys.clear(); L.step(15);
    if (WORLD.blocks[0].c !== 11) throw new Error('walking into the block did not push it');
    walk(11, 7); push(); walk(11, 8); push();
    L.step(90);
    if (!WORLD.isWalkableCell(16, 10)) throw new Error('bridge did not rise');
    light(2);
    enter();

    GAME.begin(2);
    light(0);
    walk(7, 10);
    for (let k = 0; k < 4; k++) { push(); walk(WORLD.blocks[0].c - 1, 10); }
    walk(12, 9); push();
    L.step(90);
    if (!WORLD.isWalkableCell(13, 7)) throw new Error('bridge did not rise on level 3');
    light(2);
    const plat = WORLD.platforms[0];
    walk(14, 10); dock(plat, 15);
    GAME.walkTo(V(15, 10)); until(idle, 300, 'board');
    if (!PLAYER.onPlatform) throw new Error('not on the platform');
    dock(plat, 19);
    GAME.walkTo(V(20, 10)); until(idle, 300, 'step off');
    light(1);
    walk(20, 10); dock(plat, 19);
    GAME.walkTo(V(19, 10)); until(idle, 300, 'board again');
    dock(plat, 15);
    GAME.walkTo(V(14, 10)); until(idle, 300, 'step off again');
    enter();
    L.step(120);
    if (GAME.state !== 'win') throw new Error('no win screen');
    return log;
  }).catch((e) => ['FAIL ' + e.message]);

  console.log(result.join('\n'));
  if (errors.length) console.log(errors.join('\n'));
  await browser.close();
  process.exit(result.some((l) => l.startsWith('FAIL')) || errors.length ? 1 : 0);
})();
