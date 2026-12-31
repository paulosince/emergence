import {carregar,entrarComGoogle,sair} from "./acesso.mjs";
const $ = s => document.querySelector(s);
const e = v => String(v ?? "").replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const labels = {decisao:"Decisão",instrumental:"Teste instrumental",certificado:"Certificado",fisico:"Execução física",pendente:"Pendência"};
let data, edition, navObserver;
const svg=(body,title)=>`<svg viewBox="0 0 300 154" role="img" aria-label="${e(title)}" xmlns="http://www.w3.org/2000/svg"><defs><pattern id="dots-${e(title.replace(/[^a-zA-Z0-9]/g,"").slice(0,20))}" width="14" height="14" patternUnits="userSpaceOnUse"><circle cx="1" cy="1" r=".8" fill="#24465b"/></pattern></defs><g stroke-linecap="round" stroke-linejoin="round">${body}</g></svg>`;
const line=(x1,y1,x2,y2,col="#66e3c7",dash="")=>`<path d="M${x1} ${y1}L${x2} ${y2}" stroke="${col}" stroke-width="2" fill="none" ${dash?'stroke-dasharray="'+dash+'"':""}/>`;
const rect=(x,y,w,h,c="#163d4a",s="#5fc7c6")=>`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="7" fill="${c}" stroke="${s}" stroke-width="1.5"/>`;
const circle=(x,y,r,c="#78f0ce",s="#a7e8da")=>`<circle cx="${x}" cy="${y}" r="${r}" fill="${c}" stroke="${s}" stroke-width="1.5"/>`;
const txt=(x,y,t,col="#afcdd4")=>`<text x="${x}" y="${y}" text-anchor="middle" font-size="10" font-family="ui-monospace,monospace" fill="${col}">${e(t)}</text>`;
const arrow=(x,y)=>`<path d="M${x-6} ${y-4}l6 4-6 4" stroke="#78f0ce" stroke-width="2" fill="none"/>`;
function art(visual) {
  const t=visual.type, s=visual.steps||[];
  const chips=`<div class="diagram-steps">${s.map((x,i)=>(i?'<i aria-hidden="true">→</i>':"")+`<span>${e(x)}</span>`).join("")}</div>`;
  if(t==="flow") return `<div class="flow">${s.map((x,i)=>(i?'<div class="flow-arrow" aria-hidden="true">↓</div>':"")+`<div class="flow-node">${e(x)}</div>`).join("")}</div>`;
  if(t==="bars") return s.map((x,i)=>`<div class="bar-row"><small>${e(x)}</small><div class="bar-track"><div class="bar-fill" style="width:${Math.max(0,Math.min(100,Number(visual.bars[i])||0))}%"></div></div></div>`).join("");
  if(t==="roadmap")return `<div class="roadmap-diagram">${s.map((x,i)=>`<span>${i+1} · ${e(x)}</span>`).join("")}</div>`;
  let d="";
  if(t==="cube"){
    d='<path d="M150 14 246 67 150 120 54 67Z M54 67v39l96 43 96-43V67M150 120v29M150 14v39" stroke="#7ad6d7" stroke-width="1.5" fill="#123747" fill-opacity=".55"/><path d="M102 41 198 94v33M102 94l96-53M54 87l96 43 96-43M150 53 246 106" stroke="#6fa8b5" stroke-opacity=".5" fill="none"/>'+circle(175,86,5)+txt(271,69,"L")+txt(150,10,"I")+txt(34,69,"R");
  } else if(t==="network"){
    d='<ellipse cx="150" cy="70" rx="93" ry="60" fill="#1d4959" fill-opacity=".18" stroke="#78f0ce" stroke-dasharray="4 5"/>';
    for(let j=0;j<14;j++){const a=2*Math.PI*j/14;let x=150+76*Math.cos(a),y=70+54*Math.sin(a);d+=line(150,70,x,y,"#68c8d1")+circle(x,y,3,"#86d7df");}d+=circle(150,70,12)+txt(150,142,"território ≠ matéria");
  } else if(t==="voxel"){
    for(let k=0;k<4;k++){for(let j=0;j<4;j++){d+=`<rect x="${54+j*24}" y="${17+k*24}" width="23" height="23" rx="1" fill="#216478" stroke="#79cfd2" stroke-opacity=".7"/><rect x="${150+j*24}" y="${17+k*24}" width="23" height="23" rx="1" fill="#255e48" stroke="#78f0ce" stroke-opacity=".7"/>`;}}d+=line(150,8,150,122,"#ffcb86","4 3")+txt(101,134,"Ustr A")+txt(199,134,"Ustr B")+txt(150,148,"face integral","#ffcb86");
  } else if(t==="bundle"){
    for(let j=0;j<7;j++){let y=29+j*12;d+=`<path d="M20 ${y}C90 ${y} 114 ${74+(j-3)*4} 170 ${74+(j-3)*4}S233 ${y+17} 268 ${y+17}" fill="none" stroke="${j===3?"#78f0ce":"#58abc3"}" stroke-width="${j===3?3:1.5}" opacity="${j===3?1:.65}"/>`;}d+=rect(12,18,45,109,"#143748","#5caabe")+rect(249,21,39,112,"#173f38","#78f0ce")+txt(34,143,"borda")+txt(266,143,"RIL")+circle(221,81,5);
  } else if(t==="disc"){
    d='<path d="M21 56H101V97H21Z" fill="#225267" stroke="#8cdbe0" stroke-width="1.5"/><ellipse cx="101" cy="76" rx="12" ry="21" fill="#388c83" stroke="#78f0ce" stroke-width="2"/><path d="M114 76L215 20V132Z" fill="#78f0ce" fill-opacity=".08" stroke="#78f0ce" stroke-dasharray="4 5"/>';
    for(let j=0;j<22;j++){let k=(j*19)%87, x=127+k, y=76+((j*37)%71-35)*Math.max(.2,k/87);d+=circle(x,y,1.8,"#78f0ce","#78f0ce");}d+=circle(250,76,22,"#163c46","#85dcd5")+circle(250,76,6)+txt(100,125,"disco")+txt(250,125,"soma");
  } else if(t==="collision"){
    d=rect(128,39,58,79,"#593f38","#ffcb86")+txt(157,83,"matéria","#ffcb86")+'<path d="M23 82H101Q114 82 115 62Q116 28 143 25L184 25Q208 25 208 57Q208 82 237 82H278" stroke="#153e50" stroke-width="14" fill="none"/><path d="M23 82H101Q114 82 115 62Q116 28 143 25L184 25Q208 25 208 57Q208 82 237 82H278" stroke="#78f0ce" stroke-width="2.5" fill="none"/>'+line(25,82,278,82,"#eaa975","4 5")+arrow(279,82)+txt(70,137,"desvio gradual")+txt(231,137,"retomar direção");
  } else if(t==="converge"){
    d=circle(38,36,10,"#4589a3")+circle(38,114,10,"#7ad6d7")+line(48,36,146,75,"#8acde6")+line(48,114,146,75,"#78f0ce")+circle(150,75,17,"#1c655f","#78f0ce")+line(168,75,235,75)+arrow(235,75)+rect(236,54,50,42,"#103847","#70e3c7")+txt(261,79,"RIL")+txt(38,17,"1")+txt(38,140,"2")+txt(150,111,"soma");
  } else if(t==="coincidence"){
    d=line(24,121,279,121,"#4c6d7b")+line(24,19,24,121,"#4c6d7b")+'<path d="M26 115H47V104H71V115H92V101H116V115H139V90H158V54H183V115H202V71H226V115H276" fill="none" stroke="#78f0ce" stroke-width="3"/>'
    +line(24,85,279,85,"#ffcb86","4 3")+txt(250,80,"limiar","#ffcb86")+txt(171,44,"coatividade","#78f0ce")+txt(250,140,"tempo");
  } else {
    d=line(18,80,279,80,"#56b4c4")+arrow(279,80);
    for(let i=0;i<s.length;i++){const x=29+(s.length<=1?0:i*242/(s.length-1));d+=circle(x,80,7,i===s.length-1?"#ffcb86":"#78f0ce")+txt(x,i%2?109:53,String(i+1),i===s.length-1?"#ffcb86":"#a7e8da");}d+=txt(150,140,"ordem causal / esquema");
  }
  return svg(d,s.join(" → "))+chips;
}
function panel(p,i){
 return `<article class="panel" id="${e(p.id)}" data-status="${e(p.status)}" aria-labelledby="title-${e(p.id)}"><div class="panel-head"><div class="panel-no">${String(i+1).padStart(2,"0")}</div><div class="panel-title"><div class="panel-kicker">${e(p.stage)} · ${e(p.period)}</div><h2 id="title-${e(p.id)}">${e(p.title)}</h2><p class="subtitle">${e(p.subtitle)}</p></div><span class="badge ${e(p.status)}">${e(labels[p.status]||p.status)}</span><a href="#${e(p.id)}" class="panel-anchor" aria-label="Link para este painel">#</a></div><div class="panel-grid"><div class="narrative"><div class="block"><h3>Pergunta</h3><p>${e(p.question)}</p></div><div class="block"><h3>Regra / mecanismo</h3><p>${e(p.rule)}</p></div><div class="block"><h3>Teste e resultado</h3><p>${e(p.evidence)}</p></div><div class="block limit"><h3>Limite da evidência</h3><p>${e(p.limit)}</p></div></div><div class="visual"><div class="visual-head">ESQUEMA FUNCIONAL <span>NÃO EM ESCALA</span></div><div class="diagram">${art(p.visual)}</div><div class="metric-grid">${p.metrics.map(m=>`<div class="metric"><b>${e(m.value)}</b><small>${e(m.label)}</small></div>`).join("")}</div></div></div><div class="panel-foot"><b>FONTES / EVIDÊNCIAS</b>${p.links.map(l=>`<a href="${e(l.url)}" target="_blank" rel="noopener noreferrer">${e(l.label)} ↗</a>`).join("")}</div></article>`;
}
function render(){
 const terms=$("#search").value.trim().toLocaleLowerCase("pt-BR"), status=$("#status").value;
 const all=edition.panels.map(id=>data.panels.find(p=>p.id===id)).filter(Boolean);
 const mapa=[...all].reverse().find(p=>p.metrics?.some(m=>m.label==="marcos fechados"));
 const metric=(label)=>mapa?.metrics?.find(m=>m.label===label)?.value;
 const concl=Number.parseInt(metric("marcos fechados"),10);
 $(".counter").textContent=Number.isFinite(concl)?`${metric("marcos fechados")} concluídos · ${metric("rodadas oficiais")??"—"} rodadas oficiais`:"";
 document.querySelectorAll(".milestone").forEach((el,i)=>{
   el.classList.toggle("done",Number.isFinite(concl)&&i<concl);
   el.classList.toggle("active",Number.isFinite(concl)&&i===concl);
   el.querySelector("span").textContent=String(i+1).padStart(2,"0")+(Number.isFinite(concl)?(i<concl?" · CONCLUÍDO":i===concl?" · EM CURSO":" · PENDENTE"):"");
 });
 const shown=all.map((p,i)=>({p,i})).filter(({p})=> (status==="all"||p.status===status)&&(!terms||JSON.stringify(p).toLocaleLowerCase("pt-BR").includes(terms)));
 $("#panel-count").textContent=`${shown.length} de ${all.length} painéis`;
 $("#edition-note").textContent=edition.note;
 $("#edition-source").href=edition.source.url;
 $("#edition-source").textContent=edition.source.label+" ↗";
 $("#nav").innerHTML=shown.map(({p,i})=>`<a class="navitem" href="#${e(p.id)}"><span>${String(i+1).padStart(2,"0")}</span>${e(p.title)}</a>`).join("");
 $("#panels").innerHTML=shown.length?shown.map(({p,i})=>panel(p,i)).join(""):'<p class="empty">Nenhum painel corresponde à busca. Tente limpar o filtro ou pesquisar outro termo.</p>';
 if(navObserver) navObserver.disconnect();
 if("IntersectionObserver" in window){navObserver=new IntersectionObserver(entries=>{
   const x=entries.find(en=>en.isIntersecting);if(!x)return;
   document.querySelectorAll(".navitem").forEach(a=>{const active=a.hash==="#"+x.target.id;a.classList.toggle("active",active);if(active)a.setAttribute("aria-current","location");else a.removeAttribute("aria-current")});
 },{rootMargin:"-3% 0px -66% 0px"});document.querySelectorAll(".panel").forEach(p=>navObserver.observe(p))}
}
function mostrarAcesso(estado,email){
 document.body.dataset.acesso=estado;
 $("#acesso-email").textContent=email||"";
 $("#acesso-titulo").textContent={entrar:"Atlas restrito até a publicação",negado:"Este e-mail ainda não tem acesso",erro:"Não foi possível abrir o atlas",verificando:"Conferindo o acesso…"}[estado]||"";
 $("#acesso-texto").textContent={entrar:"Os dados do atlas ficam fechados até os artigos serem publicados. Entre com a conta Google autorizada.",negado:"Entre com a conta Google autorizada, ou peça acesso ao autor.",erro:"Tente recarregar a página. Se continuar, avise o autor.",verificando:""}[estado]||"";
}
async function init(){
 $("#backtop").addEventListener("click",()=>window.scrollTo({top:0,behavior:matchMedia("(prefers-reduced-motion: reduce)").matches?"instant":"smooth"}));
 $("#entrar").addEventListener("click",async()=>{$("#entrar").disabled=true;try{await entrarComGoogle()}catch(error){console.error(error);$("#entrar").disabled=false;mostrarAcesso("erro")}});
 for(const b of document.querySelectorAll("[data-sair]"))b.addEventListener("click",async()=>{try{await sair()}finally{location.reload()}});
 mostrarAcesso("verificando");
 const acesso=await carregar();
 mostrarAcesso(acesso.estado,acesso.email);
 if(acesso.estado!=="liberado")return;
 try{
   data=acesso.dados;
   const q=new URLSearchParams(location.search).get("edicao");
   $("#edition").innerHTML=data.editions.map(x=>`<option value="${e(x.id)}">${e(x.label)}</option>`).join("");
   edition=data.editions.find(x=>x.id===q)||data.editions.find(x=>x.id===data.defaultEdition)||data.editions[0];
   $("#edition").value=edition.id;
   $("#edition").addEventListener("change",()=>{edition=data.editions.find(x=>x.id===$("#edition").value)||data.editions[0];const url=new URL(location.href);url.searchParams.set("edicao",edition.id);url.hash="";history.replaceState(null,"",url);$("#search").value="";$("#status").value="all";render()});
   $("#search").addEventListener("input",render);$("#status").addEventListener("change",render);render();
   if(location.hash){const el=document.getElementById(decodeURIComponent(location.hash.slice(1)));if(el)requestAnimationFrame(()=>el.scrollIntoView({block:"start"}));}
 }catch(error){console.error(error);$("#panels").innerHTML='<p class="empty">Não foi possível montar o atlas. Tente recarregar esta página.</p>';}
}
init();
