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
  assert.equal(await page.locator("#glass .wordmark .rust-engine").textContent(),"Rust engine");
  assert.equal(await page.locator("#scene-chrome .wordmark .rust-engine").textContent(),"Rust engine");
  assert.equal(await page.locator("#glass").evaluate(el=>getComputedStyle(el,"::before").backgroundColor),"rgba(7, 25, 47, 0.84)");
  await page.locator(".adam-play").click();
  await page.waitForFunction(()=>document.querySelector(".adam-film video").currentTime>0);
  await page.locator(".adam-film button").click();
  await page.waitForFunction(()=>document.querySelector(".adam-film video").paused);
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
  const cena=page.locator("#v20-cena");
  await page.waitForFunction(()=>document.querySelector("#v20-cena").contentWindow.emergenceAmbiente?.estado().ativo,null,{timeout:60000});
  const estadoCamera=()=>cena.evaluate(f=>f.contentWindow.emergenceAmbiente.estado());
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
  await page.waitForFunction(() => {
    const w=document.querySelector("#v20-cena")?.contentWindow;
    return !!w?.emergenceAmbiente && !!w?.emergenceReplay?.state()?.atlasAvailable;
  },null,{timeout:60000});
  await page.locator('[data-panel="config"]').click();
  assert.ok(await page.locator("#scene-chrome #sdom-zoom").isVisible());
  assert.ok(await page.locator(".gesture-guide .adam-regions").isVisible());
  const depois=await estadoCamera();
  assert.ok(depois.distancia_mm<inicial.distancia_mm*.95 && depois.direcao[2]>0,"Pinça preserva zoom e frente");
  assert.ok(await cena.evaluate(f=>f.contentWindow.emergenceReplay.state().atlasRegions));
  const botaoSala=page.getByRole("button",{name:"Sala e Adam"});
  await botaoSala.waitFor({state:"visible",timeout:10000});
  await page.getByRole("button",{name:"Adam",exact:true}).click();
  await page.locator("#v18-close").click();
  await page.waitForFunction(()=>document.querySelector("#v20-cena").contentWindow.emergenceAmbiente.estado().design);
  await page.waitForTimeout(650);
  await page.screenshot({path:"/tmp/emergence-interface-adam.png"});
  await page.locator("#v20-cena").evaluate(f=>f.contentWindow.emergenceAmbiente.retrato(true));
  await page.waitForTimeout(550);
  await page.screenshot({path:"/tmp/emergence-interface-perfil.png"});
  assert.equal(await page.frameLocator("#v20-cena").getByText(/Núcleo coclear E/).first().isVisible(),false,"Legenda cobre o rosto");
  await page.locator('[data-panel="config"]').click();
  await page.getByRole("button",{name:"Cérebro",exact:true}).click();
  await page.waitForFunction(()=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.state().atlasRegions);
  await page.locator('[data-panel="config"]').click();
  for(const [d,min,max] of [[450,.94,1],[285,.3,.5],[135,0,.001],[500,.99,1]]){
    await page.locator("#v20-cena").evaluate((f,d)=>f.contentWindow.emergenceAmbiente.inspecionar(d,d===285),d);
    await page.waitForFunction(([d,min,max])=>{
      const s=document.querySelector("#v20-cena").contentWindow.emergenceAmbiente.estado();
      return Math.abs(s.distancia_mm-d)<1 && s.opacidade>=min && s.opacidade<=max;
    },[d,min,max]);
    const {atlas}=await estadoCamera();
    assert.ok(atlas.original && atlas.ocupacao>0 && atlas.ocupacao<=.970001,JSON.stringify(atlas));
    console.log("MEDIDAS="+JSON.stringify(atlas));
    if(d===285||d===135){
      await page.locator("#v18-close").click();
      await page.waitForTimeout(550);
      await page.screenshot({path:"/tmp/emergence-interface-inspecao-"+d+".png"});
      console.log("VISTA="+(await page.screenshot({type:"jpeg",quality:75})).toString("base64"));
      await page.locator('[data-panel="config"]').click();
    }
  }
  await botaoSala.click();
  await page.locator("#v18-close").click();
  await page.waitForFunction(() => {
    const s=document.querySelector("#v20-cena")?.contentWindow?.emergenceAmbiente?.estado();
    return s?.ativo && s?.grupo_visivel && s?.sala_visivel && s?.corpo_visivel && s?.partes===31;
  },null,{timeout:20000});
  const estado=await page.locator("#v20-cena").evaluate(f=>f.contentWindow.emergenceAmbiente.estado());
  assert.equal(estado.origem_casca,"Rust: AdamCasca");
  assert.equal(estado.cabeca,"atlas histórico");
  assert.ok(estado.menor_ponto_dedos_mm>0,`Dedos atravessam o piso: ${estado.menor_ponto_dedos_mm} mm`);
  assert.ok(!estado.partes_desenhadas.some(p=>p.nome==="cabeca" || p.nome.startsWith("orelha_")));
  assert.ok(estado.partes_desenhadas.every(p=>p.tipo==="LineSegments"));
  for(const nome of ["tronco","pescoco","olho_esquerdo","olho_direito","braco_esquerdo","braco_direito","roda_esquerda","roda_direita"])
    assert.ok(estado.partes_desenhadas.some(p=>p.nome===nome),`Parte ausente: ${nome}`);
  const aviso=page.frameLocator("#v20-cena").locator("#ambiente-aviso");
  await aviso.waitFor({state:"visible"});
  await page.waitForTimeout(750);
  await page.screenshot({path:"/tmp/emergence-interface-sala.png"});
  const captura=readFileSync("/tmp/emergence-interface-sala.png");
  const pixels=await page.evaluate(async base64=>{
    const img=new Image();img.src="data:image/png;base64,"+base64;await img.decode();
    const cv=document.createElement("canvas");cv.width=img.width;cv.height=img.height;
    const ctx=cv.getContext("2d");ctx.drawImage(img,0,0);const data=ctx.getImageData(20,220,350,380).data;
    let n=0;for(let i=0;i<data.length;i+=4)if(data[i]>35&&data[i+1]>75&&data[i+2]>40)n++;
    return n;
  },captura.toString("base64"));
  assert.ok(pixels>600,"A área da cena precisa conter geometria visível; pixels="+pixels);
  const antes=estado.distancia_mm;
  await page.mouse.move(195,420);await page.mouse.wheel(0,-320);
  await page.waitForFunction(d=>{
    const s=document.querySelector("#v20-cena")?.contentWindow?.emergenceAmbiente?.estado();
    return s && s.distancia_mm<d;
  },antes,{timeout:10000});

  console.log("Estrutura, identidade, menu e carregamento dos três quadros verificados.");
} finally {
  await browser.close();
}
