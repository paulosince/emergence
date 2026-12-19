import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,existsSync} from 'node:fs';

const landing=readFileSync(new URL('../index.html',import.meta.url),'utf8');
// A antiga sala mantém seu próprio endereço, sem substituir a bancada atual.
const home=readFileSync(new URL('../sala-experimental.html',import.meta.url),'utf8');
test('a entrada atual abre a bancada de observação V20',()=>{
  assert.match(landing,/id="v20-cena"[^>]+data-src="\.\/bancada-v20\/replay\.html/);
  assert.ok(existsSync(new URL('../bancada-v20/replay.html',import.meta.url)));
});
const js=readFileSync(new URL('../app/room.js',import.meta.url),'utf8');
test('historical room and legacy body control remain accessible',()=>{
  assert.ok(home.includes('src="./app/room.js"'));
  assert.ok(home.includes('href="./body.html"'));
  assert.ok(home.includes('id="roomObstacle"'));
  assert.ok(home.includes('id="roomTimeline"'));
  assert.ok(home.includes('id="sunPatch"'));
  assert.ok(home.includes('id="obstacleShadow"'));
  assert.ok(home.includes('id="roomIncidenceList"'));
  assert.ok(home.includes('id="roomEvents"'));
  assert.ok(home.includes('id="roomRun"'));
  assert.ok(home.includes('id="roomRunAll"'));
  assert.ok(home.includes('id="roomMode"'));
  assert.ok(existsSync(new URL('../body.html',import.meta.url)));
  assert.ok(existsSync(new URL('../app/room.css',import.meta.url)));
});
test('the room inspector uses the physical simulation and does not pretend to learn',()=>{
  assert.ok(js.includes("import { createRoomScenario }"));
  assert.ok(js.includes("import { ExecutionController }"));
  assert.ok(!js.includes('runExperiment('),
    'the live view must not pre-compute the whole run');
  assert.ok(js.includes("import { DiagnosticEngine }"));
  assert.ok(js.includes('scene.world.stateAt(tMs)'));
  assert.ok(js.includes('scene.world.floorIrradianceAt'));
  assert.ok(!js.includes('Math.random('));
  assert.ok(home.includes('sem aprendizagem'));
});
