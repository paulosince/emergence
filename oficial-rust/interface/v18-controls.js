const $=s=>document.querySelector(s);
const frame=$("#v20-cena"), rodape=$("#v18-controls"),painel=$("#v18-sheet"),abrir=$('[data-panel="config"]'),fechar=$("#v18-close"),atalho=$("#sdom-regions-switch");
const op={robo:true,sala:true,ondas:false,regioes:true};
const nomes={robo:["Robô","Robot"],sala:["Sala","Room"],ondas:["Ondas sonoras","Sound waves"],regioes:["Regiões do cérebro","Brain regions"]};
const vista=()=>frame.contentWindow?.vistaAdam;
const ingles=()=>document.documentElement.lang==="en";
function zoom(){
  const z=vista()?.zoom();
  $("#sdom-zoom").textContent="Zoom · "+(z>0?z.toLocaleString(ingles()?"en":"pt-BR",{maximumFractionDigits:2})+"×":"—");
}
const botoes={};
function aplicar(){
  for(const k in op)botoes[k].setAttribute("aria-checked",String(op[k]));
  atalho.setAttribute("aria-checked",String(op.regioes));
  vista()?.aplicar({...op});zoom();
}
for(const k in op){
  const b=document.createElement("button");b.type="button";b.className="region-switch camada";
  b.setAttribute("role","switch");b.dataset.camada=k;
  b.innerHTML='<span></span><span class="region-switch-track" aria-hidden="true"></span>';
  b.onclick=()=>{op[k]=!op[k];aplicar();};
  $("#v18-sheet-content").append(b);botoes[k]=b;
}
atalho.onclick=()=>botoes.regioes.click();
function traduzir(){
  const en=ingles();
  for(const k in op)botoes[k].firstChild.textContent=nomes[k][+en];
  $("#v18-sheet-title").textContent=abrir.querySelector("span").textContent=en?"Settings":"Ajustes";
  fechar.textContent=en?"Done":"Concluir";
  atalho.title=atalho.ariaLabel=$(".adam-regions").textContent=en?"Show Sdom regions":"Exibir regiões do Sdom";
  zoom();
}
function mostrar(on){
  painel.dataset.open=String(on);painel.inert=!on;painel.setAttribute("aria-hidden",String(!on));
  abrir.setAttribute("aria-expanded",String(on));
  if(!rodape.inert)(on?fechar:abrir).focus({preventScroll:true});
}
abrir.onclick=()=>mostrar(painel.inert);fechar.onclick=()=>mostrar(false);
document.addEventListener("keydown",e=>{if(e.key==="Escape"&&!painel.inert){e.stopImmediatePropagation();mostrar(false);}},true);
function sincronizar(){
  rodape.inert=document.body.dataset.view!=="main";
  if(rodape.inert)mostrar(false);
}
new MutationObserver(sincronizar).observe(document.body,{attributes:true,attributeFilter:["data-view"]});
new MutationObserver(traduzir).observe(document.documentElement,{attributes:true,attributeFilter:["lang"]});
window.addEventListener("adam-pronto",aplicar);window.addEventListener("adam-zoom",zoom);
sincronizar();traduzir();aplicar();
