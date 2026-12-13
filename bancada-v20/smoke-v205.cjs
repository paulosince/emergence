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
 await p.goto((process.env.ORIGIN_V205||"http://127.0.0.1:8851/"));
 await p.getByRole("button",{name:"Deslize para explorar"}).click({timeout:35000});
 const config=p.locator('button[data-panel="config"]');

 await p.waitForFunction(()=>document.querySelector("#v20-cena")?.contentWindow?.emergenceReplay?.version()==="v20.5",{},{timeout:90000});
 const state=await p.evaluate(()=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.state());
 assert.equal(state.source,"v20.5");assert.equal(state.time,0,"V20.5 deve abrir em 0:00, sem mostrar o fim");assert.match(state.credit,/Nascidas/);assert(state.duration>=60);
 const capture=async name=>PNG.sync.read(await p.screenshot({path:process.env.RUNNER_TEMP+"/v205-mobile-"+name+".png",animations:"disabled"}));
 await capture("inicio-sem-espuma");
 await p.evaluate(()=>{const api=document.querySelector("#v20-cena").contentWindow.emergenceReplay;api.seek(api.state().duration);});
 const exterior=await capture("feixe");
 await config.click();await p.getByRole("button",{name:"Inspecionar Upros",exact:true}).click();await p.locator("#v18-close").click();
 const interior=await capture("upros");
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
 await capture("direito-em-1s5");
 const tempo=await p.evaluate(()=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.state().time);
 assert.equal(tempo,1.5);assert.deepEqual(erros,[]);
 await config.click();
 await p.locator("#sdom-version").selectOption("v20.4");
 await p.waitForFunction(()=>document.querySelector("#v20-cena")?.contentWindow?.emergenceReplay?.version()==="v20.4",{},{timeout:90000});
 const anterior=await p.evaluate(()=>document.querySelector("#v20-cena").contentWindow.emergenceReplay.state());
 assert.equal(anterior.duration,state.duration);assert.equal(anterior.credit,state.credit);assert.deepEqual(erros,[]);
 console.log("V20.5: dados reais, atlas 3D, modos distintos, seleção e relógio conferidos.");
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
