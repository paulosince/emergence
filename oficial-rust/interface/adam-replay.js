// Cena de referência. Não seleciona bancadas nem carrega registros de experimentos.
const canvas=document.querySelector("canvas"),palco=canvas.parentElement;
try {
  const resposta=await fetch(new URL("mapa-sdom.json",document.baseURI));
  if(!resposta.ok)throw Error("Atlas indisponível");
  const dados=await resposta.json();
  let cena;
  try{
    const {createScene}=await import("./adam-adaptador.js?v=16");
    cena=await createScene(canvas);
    cena.setAtlas(dados);
    cena.show(true);
    window.emergenceAmbiente?.retrato();
  }catch(erro){
    console.warn(erro);
    const {mapaSdom2D}=await import("../../bancada-v20/mapa-sdom-2d.js?v=pele-continua1");
    const {loadCochlearReference}=await import("../../bancada-v20/geometria-coclear.js");
    palco.innerHTML='<canvas class="atlas-projecao"></canvas><p id="aviso-gpu">Sdom · Projeção 2D</p>';
    const mapa=mapaSdom2D(palco,palco.querySelector("canvas"));
    mapa.setData(dados,await loadCochlearReference());mapa.show(true);
    cena={camadas:({regioes})=>mapa.setRegions(regioes),zoomLevel:()=>null};
  }
  window.vistaAdam={aplicar:op=>cena.camadas(op),zoom:()=>cena.zoomLevel()};
  window.addEventListener("emergence:camera",()=>parent.dispatchEvent(new Event("adam-zoom")));
  parent.dispatchEvent(new Event("adam-pronto"));
}catch(erro){console.error(erro);document.querySelector("#cena-erro").hidden=false;}
