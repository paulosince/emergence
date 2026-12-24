const {chromium}=require("playwright"),assert=require("node:assert/strict");
const path=require("node:path");
const tree=path.dirname(path.dirname(require.resolve("three")));
(async()=>{
 const browser=await chromium.launch({args:["--enable-unsafe-swiftshader","--use-angle=swiftshader"]});
 try {
  const p=await browser.newPage({viewport:{width:390,height:844},locale:"pt-BR",isMobile:true,hasTouch:true});
  const errors=[];p.on("pageerror",e=>errors.push(e.message));
  p.on("console",c=>{if(c.type()==="error"&&/THREE|Shader/.test(c.text()))errors.push(c.text());});
  const origin="https://cdn.jsdelivr.net/npm/three@0.160.0/";
  await p.route(origin+"**",async r=>r.fulfill({path:path.join(tree,r.request().url().slice(origin.length)),contentType:"text/javascript",headers:{"Access-Control-Allow-Origin":"*"}}));
  await p.goto("http://127.0.0.1:8851/");
  await p.getByRole("button",{name:"Deslize para explorar"}).click({timeout:45000});
  await p.waitForFunction(()=>document.querySelector("#v20-cena")?.contentWindow?.emergenceReplay?.version()==="v20.5",{},{timeout:105000});
  for(const versao of ["v20.5","v20.4","v20.3","v20.2","v20.1","v20"]){
    const result=await p.evaluate(async ver=>{
      const f=document.querySelector("#v20-cena"),w=f.contentWindow,a=w.emergenceReplay;
      if(a.version()!==ver)await a.selectVersion(ver);
      a.seek(0);
      await new Promise(r=>w.requestAnimationFrame(()=>w.requestAnimationFrame(r)));
      const ini=a.statusCoclea();
      let pulse=null;
      if(ver==="v20.3"){
        for(const t of [.3,1,2,4,6,9,12,18,22,33]){
          a.seek(t);await new Promise(r=>w.requestAnimationFrame(()=>w.requestAnimationFrame(r)));
          const state=a.statusCoclea();if(state.halo.includes(true)){pulse={t,halo:state.halo};break;}
        }
        a.seek(a.state().duration);await new Promise(r=>w.requestAnimationFrame(()=>w.requestAnimationFrame(r)));
      }
      const fim=a.statusCoclea();
      if(ver!=="v20")f.contentDocument.querySelector("#coclea").click();
      return {ini,fim,version:a.version(),pulse,mesh:a.estadoContagem205()?.malhasCocleares};
    },versao);
    console.log(versao,JSON.stringify(result));
    assert.equal(result.version,versao);
    assert.equal(result.ini.compartilhada,versao!=="v20");
    assert.deepEqual(result.ini.halo,[false,false]);
    if(versao==="v20.5")assert(result.mesh.every(x=>x.triangles===x.lados*2&&x.desvio<1e-5));
    if(versao==="v20.3"){assert(result.pulse,"nenhuma incidência visível no replay com dados por quadro");assert.deepEqual(result.fim.halo,[false,false]);}
    await p.screenshot({path:process.env.RUNNER_TEMP+"/coclea-"+versao+".png"});
  }

  for(const [v,id,api] of [["v18","v18","emergenceV18"],["v19","v19-cena","emergenceV19"]]){
    await p.goto("http://127.0.0.1:8851/?experimento="+v);
    await p.getByRole("button",{name:"Deslize para explorar"}).click({timeout:45000});
    await p.waitForFunction(({id,api,v})=>{const f=document.getElementById(id);return document.body.dataset.experiment===v&&!!f?.contentWindow?.[api];},{id,api,v},{timeout:75000});
    console.log("Captura histórica via URL oficial: "+v);
    await p.screenshot({path:process.env.RUNNER_TEMP+"/coclea-"+v+".png",animations:"disabled"});
  }
  assert.deepEqual(errors,[]);
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
