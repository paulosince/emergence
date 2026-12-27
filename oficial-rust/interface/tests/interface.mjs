import assert from "node:assert/strict";
import { chromium } from "playwright";

const browser = await chromium.launch({headless:true,args:["--no-sandbox"]});
const context = await browser.newContext({viewport:{width:390,height:844},deviceScaleFactor:1,reducedMotion:"reduce"});
await context.addInitScript(() => {
  const d = new Date();
  localStorage.setItem("emergence.splash-day",[d.getFullYear(),d.getMonth()+1,d.getDate()].join("-"));
});
try {
  const old = await context.newPage();
  const page = await context.newPage();
  await old.goto("http://127.0.0.1:8765/index.html",{waitUntil:"domcontentloaded"});
  await page.goto("http://127.0.0.1:8765/oficial-rust/interface/index.html",{waitUntil:"domcontentloaded"});
  await page.waitForFunction(()=>document.querySelector("#glass")?.dataset.state==="return",{timeout:20000});
  const structure = p => p.evaluate(() => ({
    ids:[...document.querySelectorAll("[id]")].map(e=>e.id).sort(),
    textKeys:[...document.querySelectorAll("[data-i]")].map(e=>e.dataset.i).sort(),
    options:[...document.querySelectorAll("#experiment option")].map(e=>e.value)
  }));
  assert.deepEqual(await structure(page),await structure(old),"IDs, textos traduzíveis e opções da interface histórica");
  assert.equal(await page.locator("#glass .wordmark .rust-engine").innerText(),"Rust engine");
  assert.equal(await page.locator("#scene-chrome .wordmark .rust-engine").innerText(),"Rust engine");
  assert.equal(await page.locator("#glass").evaluate(el=>getComputedStyle(el,"::before").backgroundColor),"rgba(7, 25, 47, 0.84)");
  await old.screenshot({path:"/tmp/emergence-interface-anterior.png"});
  await page.screenshot({path:"/tmp/emergence-interface-rust.png"});
  await page.selectOption("#experiment","v18");
  await page.locator("#glass .swipe").click();
  await page.waitForFunction(()=>document.querySelector("#glass")?.dataset.state==="closed",{timeout:10000});
  const frame=page.frameLocator("#v18");
  await frame.locator("#tela").waitFor({state:"attached",timeout:20000});
  assert.equal(await frame.locator("title").textContent(),"Cóclea em luz");
  const base = await page.locator("#v18").evaluate(f=>f.contentDocument.baseURI);
  assert.ok(base.endsWith("/toy-experiments/v18/"),base);
  await page.locator("#scene-chrome .reopen").click();
  await page.selectOption("#experiment","v19");
  await page.locator("#glass .swipe").click();
  await page.waitForFunction(()=>document.querySelector("#glass")?.dataset.state==="closed",{timeout:10000});
  await page.frameLocator("#v19-cena").locator("#palco").waitFor({state:"attached",timeout:20000});
  await page.locator("#scene-chrome .reopen").click();
  await page.selectOption("#experiment","v20");
  await page.locator("#glass .swipe").click();
  await page.waitForFunction(()=>document.querySelector("#glass")?.dataset.state==="closed",{timeout:10000});
  await page.frameLocator("#v20-cena").locator("canvas").first().waitFor({state:"attached",timeout:20000});
  const v20Base=await page.locator("#v20-cena").evaluate(f=>f.contentDocument.baseURI);
  assert.ok(v20Base.endsWith("/bancada-v20/"),v20Base);
  await page.screenshot({path:"/tmp/emergence-interface-cena.png"});
  console.log("Estrutura, identidade, menu e carregamento dos três quadros verificados.");
} finally {
  await browser.close();
}
