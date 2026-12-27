import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import { chromium } from "playwright";

const browser = await chromium.launch({headless:true,args:["--no-sandbox","--use-gl=angle","--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
const context = await browser.newContext({viewport:{width:390,height:844},deviceScaleFactor:1,reducedMotion:"reduce"});
await context.addInitScript(() => {
  const d = new Date();
  localStorage.setItem("emergence.splash-day",[d.getFullYear(),d.getMonth()+1,d.getDate()].join("-"));
});
try {
  const page=await context.newPage();
  page.on("pageerror",e=>console.log("ERRO",e.message));
  page.on("console",m=>{if(m.type()==="warning")console.log(m.text().slice(0,140));});
  await page.goto("http://127.0.0.1:8765/oficial-rust/interface/?versao=v20.5");
  await page.waitForFunction(()=>document.querySelector("#glass").dataset.state==="return");
  assert.equal(await page.locator("select,#v18-seek,#v18-play").count(),0);
  await page.locator(".adam-play").click();
  await page.waitForFunction(()=>document.querySelector(".adam-film video").currentTime>0);
  await page.locator(".adam-film button").click();
  await page.waitForFunction(()=>document.querySelector(".adam-film video").paused);
  await page.locator("#glass .swipe").click();
  const cena=page.locator("#v20-cena");
  await page.waitForFunction(()=>document.querySelector("#v20-cena").contentWindow.emergenceAmbiente?.estado().design,null,{timeout:60000});
  const estadoCamera=()=>cena.evaluate(f=>f.contentWindow.emergenceAmbiente.estado());
  const abrir=page.locator('[data-panel="config"]'),fechar=page.locator("#v18-close");
  await abrir.click();
  const switches=page.locator("#v18-sheet [role=switch]");
  assert.deepEqual(await switches.allTextContents(),["Robô","Sala","Ondas sonoras","Regiões do cérebro"]);
  await page.waitForTimeout(400);
  await page.screenshot({path:"/tmp/emergence-interface-ajustes.png"});
  console.log("VISTA="+(await page.screenshot({type:"jpeg",quality:70})).toString("base64"));
  const alternar=async i=>{const b=switches.nth(i),antes=await b.getAttribute("aria-checked");await b.click();assert.notEqual(await b.getAttribute("aria-checked"),antes);};
  await alternar(0);
  await page.waitForFunction(()=>!document.querySelector("#v20-cena").contentWindow.emergenceAmbiente.estado().design);
  await alternar(0);await alternar(1);await alternar(2);await alternar(3);
  const atalho=page.locator("#sdom-regions-switch");
  assert.equal(await atalho.getAttribute("aria-checked"),"false");
  await fechar.click();await atalho.click();await abrir.click();
  assert.equal(await switches.nth(3).getAttribute("aria-checked"),"true");
  await cena.evaluate(f=>f.contentWindow.emergenceAmbiente.irParaSala());
  await page.waitForFunction(()=>document.querySelector("#v20-cena").contentWindow.emergenceAmbiente.estado().distancia_mm>2000);
  assert.equal((await estadoCamera()).sala_visivel,false);
  await alternar(1);await fechar.click();
  await page.waitForFunction(()=>document.querySelector("#v20-cena").contentWindow.emergenceAmbiente.estado().sala_visivel);
  await cena.evaluate(f=>f.contentWindow.emergenceAmbiente.inspecionar(285));
  await page.waitForFunction(()=>document.querySelector("#v20-cena").contentWindow.emergenceAmbiente.estado().distancia_mm<300);
  const inicial=await estadoCamera();
  const dev=await context.newCDPSession(page);
  const toque=(type,d)=>dev.send("Input.dispatchTouchEvent",{type,touchPoints:d?[{x:195-d,y:380,id:1},{x:195+d,y:380,id:2}]:[]});
  await toque("touchStart",65);
  for(const d of [72,80,90,100])await toque("touchMove",d);
  await toque("touchEnd",0);
  await page.waitForFunction(d=>document.querySelector("#v20-cena").contentWindow.emergenceAmbiente.estado().distancia_mm<d*.95,inicial.distancia_mm);
  await page.setViewportSize({width:390,height:820});
  await page.setViewportSize({width:390,height:844});
  await page.screenshot({path:"/tmp/emergence-interface-cena.png",timeout:60000});


  assert.ok(await page.locator("#scene-chrome #sdom-zoom").isVisible());
  assert.ok(await page.locator(".gesture-guide .adam-regions").isVisible());
  const depois=await estadoCamera();
  assert.ok(depois.distancia_mm<inicial.distancia_mm*.95 && depois.direcao[2]>0,"Pinça preserva zoom e frente");
  assert.ok(await cena.evaluate(f=>f.contentWindow.emergenceReplay.state().atlasRegions));
  assert.ok(depois.atlas.original);
} finally {await browser.close();}
