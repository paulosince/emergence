const {chromium}=require("playwright"),assert=require("node:assert/strict");
const path=require("node:path"),{PNG}=require("pngjs");
const tree=path.dirname(path.dirname(require.resolve("three")));
(async()=>{
 const browser=await chromium.launch({headless:true,args:["--enable-unsafe-swiftshader","--use-angle=swiftshader"]});
 try{
 const p=await browser.newPage({viewport:{width:390,height:844},locale:"pt-BR",isMobile:true,hasTouch:true,reducedMotion:"reduce"});
 const erros=[];
 p.on("pageerror",e=>erros.push(e.message));
 p.on("console",c=>{if(c.type()==="error"&&/THREE|Shader/.test(c.text()))erros.push(c.text());});
 const origin="https://cdn.jsdelivr.net/npm/three@0.160.0/";
 await p.route(origin+"**",async r=>{
   const item=r.request().url().slice(origin.length);
   await r.fulfill({path:path.join(tree,item),contentType:"text/javascript",headers:{"Access-Control-Allow-Origin":"*"}});
 });
 await p.goto("http://127.0.0.1:8851/");
 await p.getByRole("button",{name:"Deslize para explorar"}).click({timeout:35000});
 const config=p.locator('button[data-panel="config"]');

 await p.waitForFunction(()=>document.querySelector("#v20-cena")?.contentWindow?.emergenceReplay?.version()==="v20.5",{},{timeout:90000});
 const state=await p.evaluate(()=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.state());
 assert.equal(state.source,"v20.5");assert.match(state.credit,/Nascidas/);assert(state.duration>=60);
 const capture=async name=>PNG.sync.read(await p.screenshot({path:process.env.RUNNER_TEMP+"/v204-mobile-"+name+".png",animations:"disabled"}));
 assert.equal(state.time,0);
 assert.match(state.credit,/Junção coclear visível/);
 const juncoes=await p.evaluate(()=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.estadoContagem205().juncoesCocleares);
 assert(juncoes.length===2&&juncoes.every(n=>n===64),"faltam ligações renderizadas junto à cóclea");
 const continuidade=await p.evaluate(()=>{const a=document.querySelector("#v20-cena").contentWindow.emergenceReplay;
   return [0,a.state().duration/2,a.state().duration].map(t=>{a.seek(t);return a.estadoContagem205().malhasCocleares;});});
 for(const amostra of continuidade) {
   assert.equal(amostra.length,2);
   for(const j of amostra)assert(j&&j.comprimento>.15&&j.minAlpha>.9&&j.triangles===2*j.lados&&j.desvio!==null&&j.desvio<1e-5,JSON.stringify(j));
 }
 await p.evaluate(()=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.seek(0));
 console.log("União da malha nos dois lados em início/meio/fim: "+JSON.stringify(continuidade));
 await p.evaluate(()=>document.querySelector("#v20-cena").contentDocument.querySelector("#coclea").click());
 const zero=await capture("coclea-em-zero");
 await config.click();await p.getByRole("button",{name:"Inspecionar Upros",exact:true}).click();await p.locator("#v18-close").click();
 const semGuias=await capture("inspecao-em-zero");
 const dif=zero.data.reduce((n,v,k)=>n+(k%4===2&&Math.abs(v-semGuias.data[k])>18?1:0),0);
 assert(dif>100,"a referência não aparece separada do modo de inspeção");
 await config.click();await p.getByRole("button",{name:"Feixe orgânico",exact:true}).click();
 await p.getByRole("button",{name:"Esquerdo",exact:true}).click();await p.locator("#v18-close").click();
 await config.click();
 const toggle=p.getByRole("button",{name:"Abertura por contagem (teste)",exact:true});
 assert.equal(await toggle.getAttribute("aria-pressed"),"true");
 await p.locator("#v18-close").click();
 const prova=await p.evaluate(()=>{
   const a=document.querySelector("#v20-cena").contentWindow.emergenceReplay;const out=[];
   for(let i=0;i<=34;i++){a.seek(i/10);out.push([i/10,a.estadoContagem205()]);}
   return out;
 });
 assert.equal(prova[0][1].antecipadas,0);
 assert(prova.some(([,x])=>x.lotes>0),"não reconheceu grupos nascidos");
 const primeira=prova.find(([,x])=>x.antecipadas>0);
 assert(primeira,"nenhuma abertura antecipada no replay de teste");
 await p.evaluate(t=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.seek(t),primeira[0]);
 await capture("abertura-por-contagem");
 console.log("Primeira abertura antecipada na amostragem: "+JSON.stringify(primeira));
 await config.click();await toggle.click();await p.locator("#v18-close").click();
 await p.evaluate(()=>{const api=document.querySelector("#v20-cena").contentWindow.emergenceReplay;api.seek(api.state().duration);});
 await config.click();await p.getByRole("button",{name:"Inspecionar Upros",exact:true}).click();await p.locator("#v18-close").click();
 const interior=await capture("upros");
 await config.click();await p.getByRole("button",{name:"Feixe orgânico",exact:true}).click();await p.locator("#v18-close").click();
 const exterior=await capture("feixe");
 let mudaram=0, brilham=0;
 for(let y=140;y<Math.min(exterior.height-240,580);y++)for(let x=5;x<exterior.width-5;x++){
   const z=(y*exterior.width+x)*4;
   if(exterior.data[z+2]>exterior.data[z]+13&&exterior.data[z+1]>exterior.data[z]+6)brilham++;
   const d=Math.abs(exterior.data[z+2]-interior.data[z+2])+Math.abs(exterior.data[z+1]-interior.data[z+1]);
   if(d>16)mudaram++;
 }
 assert(brilham>80,"O enquadramento não mostrou superfície ciano");
 assert(mudaram>100,"A inspeção não mudou o que se vê no atlas");
 await config.click();await p.getByRole("button",{name:"Direito",exact:true}).click();await p.locator("#v18-close").click();
 await p.evaluate(()=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.seek(1.5));
 const tempo=await p.evaluate(()=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.state().time);
 assert.equal(tempo,1.5);assert.deepEqual(erros,[]);
 // Simula a visita de uma PWA que ficou aberta durante uma publicação.
 await p.route(/\?_cena=/,async route=>{
   const current=await route.fetch();
   const html=await current.text();
   await route.fulfill({response:current,body:html.replaceAll("v205-pelecoclear8","v205-pelecoclear8-revalidado")});
 });
 await p.waitForTimeout(2750);
 await p.evaluate(()=>window.dispatchEvent(new Event("online")));
 await p.waitForFunction(()=>{
   const frame=document.querySelector("#v20-cena"),api=frame.contentWindow?.emergenceReplay;
   return frame.src.includes("revalidado")&&api?.version()==="v20.5"&&api.state().time===1.5;
 },{},{timeout:90000});
 // Reopen the regular app after the synthetic revalidation check, so the
 // historical picker is tested outside the asynchronous restore transition.
 await p.unroute(/\?_cena=/);
 await p.reload();
 const intro=p.getByRole("button",{name:"Deslize para explorar"});
 if(await intro.isVisible())await intro.click();
 await p.waitForFunction(()=>document.querySelector("#v20-cena")?.contentWindow?.emergenceReplay?.version()==="v20.5",{},{timeout:90000});
 if(!(await p.locator("#sdom-version").isVisible()))await config.click();
 await p.locator("#sdom-version").selectOption("v20.4");
 await p.waitForFunction(()=>document.querySelector("#v20-cena")?.contentWindow?.emergenceReplay?.version()==="v20.4",{},{timeout:90000});
 assert.equal(await p.evaluate(()=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.estadoContagem205()),null);
 await p.getByRole("button",{name:"Abertura por contagem (teste)",exact:true}).waitFor({state:"hidden",timeout:12000});
 console.log("V20.4: dados reais, atlas 3D, modos distintos, seleção e relógio conferidos.");
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
