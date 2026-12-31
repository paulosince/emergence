const { chromium }=require("playwright");
const assert=require("node:assert/strict");
const fs=require("node:fs");
const path=require("node:path");
// O SDK do Neon é trocado por um módulo falso: o teste não depende de rede nem de conta Google.
const SDK_URL="https://cdn.jsdelivr.net/npm/@neon/neon-js@0.10.5/+esm";
const dados=fs.readFileSync(path.join(__dirname,"tests","fixture.json"),"utf8");
const sdk=({sessao,dados})=>`export function createClient(){return{auth:{getSession:async()=>({data:${JSON.stringify(sessao)}}),signIn:{social:async o=>{window.__login=o}},signOut:async()=>{}},schema:()=>({rpc:async()=>({data:${dados},error:null})})}}`;
const liberado=sdk({sessao:{session:{token:"t"},user:{email:"owner@example.com"}},dados});
const semSessao=sdk({sessao:null,dados:"null"});
const negado=sdk({sessao:{session:{token:"t"},user:{email:"outra@example.com"}},dados:"null"});
async function abrir(browser,modulo,opcoes={viewport:{width:1440,height:1000}}){
 const page=await browser.newPage(opcoes);
 page.on("pageerror",e=>errors.push(e.message));
 let pediuDadosJson=false;
 page.on("request",r=>{if(r.url().endsWith("/dados.json"))pediuDadosJson=true});
 await page.route(SDK_URL,route=>route.fulfill({contentType:"application/javascript",body:modulo}));
 await page.goto("http://127.0.0.1:8123/atlas-v21/",{waitUntil:"networkidle"});
 page.pediuDadosJson=()=>pediuDadosJson;
 return page;
}
const errors=[];
(async()=>{
 const browser=await chromium.launch({headless:true});
 // Sem login: só o cartão de acesso, nenhum painel e nenhum pedido a dados.json.
 const fora=await abrir(browser,semSessao);
 await fora.locator("#entrar").waitFor();
 assert.equal(await fora.getAttribute("body","data-acesso"),"entrar");
 assert.equal(await fora.locator(".panel").count(),0);
 assert.ok(!(await fora.locator(".workspace").isVisible()));
 assert.ok(!fora.pediuDadosJson());
 await fora.click("#entrar");
 assert.equal(await fora.evaluate(()=>window.__login.provider),"google");
 // O arquivo editorial antigo não pode ser servido em nenhuma página.
 const antigo=await fora.request.get("http://127.0.0.1:8123/atlas-v21/dados.json");assert.equal(antigo.status(),404);
 await fora.screenshot({path:"atlas-login.png",fullPage:false});
 // Conta sem permissão: aviso, sem painéis.
 const outra=await abrir(browser,negado);
 await outra.locator(".sair-card").waitFor();
 assert.equal(await outra.getAttribute("body","data-acesso"),"negado");
 assert.equal(await outra.locator(".panel").count(),0);
 // Liberado: a experiência de antes, com os dados vindos do banco.
 const page=await abrir(browser,liberado);
 await page.locator(".panel").first().waitFor();
 assert.equal(await page.locator(".panel").count(),3);
 assert.ok(!page.pediuDadosJson());
 await page.screenshot({path:"atlas-desktop.png",fullPage:false});
 await page.selectOption("#edition","fixture-old");assert.equal(await page.locator(".panel").count(),2);
 await page.fill("#search","cubo");assert.ok(await page.locator(".panel").count()>0&&await page.locator(".panel").count()<2);
 await page.fill("#search","");await page.selectOption("#status","fisico");assert.ok(await page.locator(".panel").count()>0&&await page.locator(".panel:not([data-status=fisico])").count()===0);
 await page.selectOption("#edition","fixture-new");assert.equal(await page.locator(".panel").count(),3);
 const mobile=await abrir(browser,liberado,{viewport:{width:390,height:844},isMobile:true,deviceScaleFactor:1,hasTouch:true});
 await mobile.locator(".panel").first().waitFor();
 assert.equal(await mobile.locator(".panel").count(),3);
 assert.ok(await mobile.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
 await mobile.screenshot({path:"atlas-mobile.png",fullPage:false});
 await browser.close();assert.deepEqual(errors,[]);console.log("Atlas: login, acesso negado, liberado em desktop/móvel, 3/2 painéis, busca e filtro validados");
})().catch(e=>{console.error(e);process.exit(1)});
