import {USTR_PONTA_FRACAO} from "./ponta-ustr.js?v=2";
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { EffectComposer } from "three/addons/postprocessing/EffectComposer.js";
import { RenderPass } from "three/addons/postprocessing/RenderPass.js";
import { UnrealBloomPass } from "three/addons/postprocessing/UnrealBloomPass.js";
import { OutputPass } from "three/addons/postprocessing/OutputPass.js";

// Componentes originais copiados de toy-experiments/v19/index.html @ af0e98fdb7a132ef4bd0389e71fb48504be04665.
// Dados, sincronismo, espelhamento para dois ouvidos e moldura ficam no adaptador.
export async function componentesV19(palco) {
  const css = getComputedStyle(document.documentElement);
  const cor = n => new THREE.Color(css.getPropertyValue(n).trim());
  function dec(s, Tipo) { const b = atob(s), u = new Uint8Array(b.length); for (let i = 0; i < b.length; i++) u[i] = b.charCodeAt(i); return new Tipo(u.buffer); }
  const ref=await (await fetch(new URL("../toy-experiments/v19/visual/instante-zero.json",import.meta.url))).json();
  const dados=ref;
  const MM = dados.cubo_mm, O = dados.ouvidos, LARG = dados.largura;
  const NF=2, FR=.02, SUB=LARG, meta={som_db_max:90};
  const S={E:new Uint8Array(128),D:new Uint8Array(128)};
  const CAN=new Uint8Array(4);
  const V18="", BASE="";
  const meia=2500*MM,LADO={E:-1,D:1};
  let T=0;
const cena = new THREE.Scene();
cena.background = cor("--palco");
const camera = new THREE.PerspectiveCamera(45, 1, 0.01, 5000);
const render = new THREE.WebGLRenderer({ antialias: false, powerPreference: "high-performance" });
render.setPixelRatio(Math.min(devicePixelRatio, 2));
palco.appendChild(render.domElement);
const alvoMSAA = new THREE.WebGLRenderTarget(4, 4, { type: THREE.HalfFloatType, samples: 4 });
const composer = new EffectComposer(render, alvoMSAA);
composer.addPass(new RenderPass(cena, camera));
const bloom = new UnrealBloomPass(new THREE.Vector2(256, 256), 0.7, 0.4, 0.55);
composer.addPass(bloom);
composer.addPass(new OutputPass());
const ctrl = new OrbitControls(camera, render.domElement);
// Camera distances are display units (mm); these constants do not modify the replay.
const MIN_ORBIT = 0.0005;
const SDOM_FOCO_REFERENCIA_MM=154*Math.hypot(.56,.31,1);
function zoomSdomDaCamera(){
  // World-space scale relative to one fixed overview; no viewport terms.
  const foco=camera.position.distanceTo(ctrl.target);
  return SDOM_FOCO_REFERENCIA_MM/Math.max(MIN_ORBIT,foco);
}
ctrl.enableDamping = true;
ctrl.minDistance = MIN_ORBIT;
ctrl.maxDistance = 4000;
ctrl.zoomToCursor = true;
ctrl.screenSpacePanning = true;
function ajustarSensibilidadeCamera() {
  const dist = camera.position.distanceTo(ctrl.target);
  const scale = THREE.MathUtils.smoothstep(Math.log10(Math.max(dist, MIN_ORBIT)), Math.log10(.1), Math.log10(80));
  // Only slow the final stretch of the orbit. Intermediate and overview
  // gestures retain their previous sensitivity; the transition is continuous.
  const closeDistance=Math.min(dist,ctrl.sdomDepth??Infinity);
  const micro = 1 - THREE.MathUtils.smoothstep(closeDistance, .20, 1.6);
  // OrbitControls scales a pan by the distance to its pivot, not the
  // nearby tissue. Inspection can be microscopic while that pivot is far
  // away (e.g. 32×), so also reduce gestures by camera-to-nucleus distance.
  const inspection = 1 - THREE.MathUtils.smoothstep(ctrl.sdomDepth??Infinity, .80, 2.6);
  ctrl.rotateSpeed = (.035 + .865 * scale) * (1 - .48 * micro) * (1 - .91 * inspection);
  // OrbitControls uses zoomSpeed for pinch as well as the wheel. Leave
  // full 1:1 dolly response in the SDOM, including inside either nucleus.
  ctrl.zoomSpeed = ctrl.atlasPinchLivre ? 1 : (.55 + .85 * scale) * (1 - .34 * micro) * (1 - .81 * inspection);
  ctrl.panSpeed = 1.2 * (1 - .34 * micro) * (1 - .935 * inspection);
  if(ctrl.birthNavigation){
    // Soften close drag only in V20.2. Pinch retains its previous gain.
    ctrl.rotateSpeed*=1+.75*inspection;
    ctrl.panSpeed*=1+.75*inspection;
  }
  if(ctrl.localGrowthNavigation){
    // The fixture is already framed in sub-millimetre units. The atlas
    // distance brakes nearly zeroed its drag response. Use a bounded orbit
    // in screen pixels; OrbitControls already scales pan by pivot distance.
    const near=THREE.MathUtils.smoothstep(dist,.035,.8);
    ctrl.rotateSpeed=.28+.24*near;
    ctrl.panSpeed=.78+.22*near;
  }else if(ctrl.growthFine){
    // Keep the previously tuned drag curve, separate from the readout.
    const viewZoom=Math.max(154,128/Math.max(.24,camera.aspect))/Math.max(MIN_ORBIT,dist);
    const inspect=THREE.MathUtils.smoothstep(viewZoom,1.8,5.4);
    // Ease off the second brake when already inspecting individual units.
    // The original distance-dependent limits remain active at all scales.
    const relief=THREE.MathUtils.smoothstep(viewZoom,82,168);
    ctrl.rotateSpeed *= 1-.94*inspect+.26*relief;
    ctrl.panSpeed *= 1-.90*inspect+.32*relief;
    // Do not apply the drag brake to zoom.
  }
}
ctrl.addEventListener("change", ajustarSensibilidadeCamera);
ajustarSensibilidadeCamera();

// Uniformes comuns: tamanho de um pixel no mundo (por unidade de profundidade), foco (distância da órbita) e cor de fundo (névoa).
const COMUM = { uPix: { value: 0.001 }, uFoco: { value: 100 }, uFundo: { value: cor("--palco") }, uMinU: { value: 1.5 }, uRU: { value: 0.01 } };
const NEVOA = `float dd = max(0.0, -mv.z - uFoco) / (max(uFoco * 6.0, 0.35)); vFog = exp(-dd * dd);`;

// Shared shading for the Ustr silhouette and its continuous processes.
const SOMBRA_UNIDADE = `vec3 sombraUnidade(vec2 q, vec3 cor, vec3 ativa, float luz) {
  float d2 = min(dot(q, q), 1.0);
  vec3 n = vec3(q, sqrt(1.0 - d2));
  float dif = max(dot(n, normalize(vec3(-0.35, 0.6, 0.72))), 0.0), rim = pow(1.0 - n.z, 3.0);
  vec3 repouso = cor * (0.07 + 0.45 * dif) + cor * rim * 0.35;
  vec3 aceso = ativa * (0.55 + 1.3 * dif) + ativa * rim * 1.6;
  return mix(repouso, aceso, clamp(luz, 0.0, 1.0));
}`;

// (1) unidades como bolas: cartões que sempre olham para a câmera, sombreados como esferas; tamanho real no mundo,
//     com mínimo em pixels para continuarem visíveis de longe
function bolas(centros, raio, minPx, corBase, corAtiva, forma = 0) {
  const g = new THREE.InstancedBufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0], 3));
  g.setIndex([0, 1, 2, 0, 2, 3]);
  g.setAttribute("centro", new THREE.InstancedBufferAttribute(centros, 3));
  const luz = new Float32Array(centros.length / 3), aL = new THREE.InstancedBufferAttribute(luz, 1);
  aL.setUsage(THREE.DynamicDrawUsage); g.setAttribute("luz", aL); g.instanceCount = luz.length;
  const detailed=forma>1.5;
  if(detailed)g.setAttribute("pontasLigadas",new THREE.InstancedBufferAttribute(new Float32Array(luz.length),1).setUsage(THREE.DynamicDrawUsage));
  const m = new THREE.ShaderMaterial({
    uniforms: { ...COMUM, cor: { value: corBase }, ativa: { value: corAtiva || corBase }, raio: { value: raio }, minPx: { value: minPx }, semNevoa: { value: 0 }, forma: { value: forma }, opacidadeUnidade:{value:1},
      uBirthCenter:{value:new THREE.Vector3()},uBirthAxis:{value:new THREE.Vector3()},uBirthOpen:{value:0} },
    vertexShader: `attribute vec3 centro; attribute float luz; ${detailed?"attribute float pontasLigadas;":""} uniform float raio, minPx, uPix, uFoco, semNevoa, forma, uBirthOpen;
      uniform vec3 uBirthCenter, uBirthAxis;
      varying vec2 vC, vOrg, vBirth; varying float vL, vFog, vMask;
      void main(){ vec4 mv = modelViewMatrix * vec4(centro, 1.0); float r = max(raio, 0.5 * minPx * (-mv.z) * uPix);
        // Use true projected size, not the minimum distant glyph size.
        vOrg = vec2(0.0); vMask = ${detailed?"pontasLigadas":"0.0"};
        vBirth=vec2(0.0);
        if(uBirthOpen>0.0 && distance(centro,uBirthCenter)<0.000001){
          vec2 facing=(mat3(modelViewMatrix)*uBirthAxis).xy;
          vBirth=uBirthOpen*facing/max(0.25,length(facing));
        }
        if (forma > 1.5) {
          vOrg.x = smoothstep(5.0, 14.0, 2.0 * raio / max(0.000001, -mv.z * uPix));
          vOrg.y = fract(dot(centro, vec3(29.7, 121.3, 57.1)));
        }
        mv.xy += position.xy * r; vC = position.xy; vL = luz; ${NEVOA} vFog = max(vFog, semNevoa); gl_Position = projectionMatrix * mv; }`,
    fragmentShader: `uniform vec3 cor, ativa, uFundo; uniform float forma, opacidadeUnidade; varying vec2 vC, vOrg, vBirth; varying float vL, vFog, vMask;
      ${SOMBRA_UNIDADE}
      float juntaSuave(float a,float b,float k){
        float h=max(k-abs(a-b),0.0)/k;
        return min(a,b)-.25*k*h*h;
      }
      void main(){ if (vL < -0.5) discard; vec2 q = vC; if (forma > 0.5) { float ang = atan(vC.y, vC.x), rr = length(vC);
          float R = 0.32 + 0.68 * pow(abs(cos(3.0 * ang)), 5.0);
          if (vOrg.x > 0.0) {
            // At inspection scale, use straight capsules with rounded caps.
            // A connected capsule is replaced by one continuous bridge.
            float a = ang + vOrg.y * 6.2831853;
            float sector = floor(a / 1.04719755 + 0.5);
            float alongAngle = sector * 1.04719755 - vOrg.y * 6.2831853;
            vec2 direction = vec2(cos(alongAngle),sin(alongAngle));
            float connected = mod(floor(vMask / exp2(mod(sector+6.0,6.0))),2.0);
            float soma = rr - 0.40;
            float along = dot(vC,direction), across = dot(vC,vec2(-direction.y,direction.x));
            vec2 sleeve = vC-direction*clamp(along,0.27,0.88);
            // Broaden the emerging shoulder, not the cylindrical end.
            float armRadius = ${USTR_PONTA_FRACAO} + .135*(1.0-smoothstep(.28,.71,along));
            float arm = connected > 0.5 ? 2.0 : length(sleeve)-armRadius;
            // Move free projections sideways around the soma, keeping the
            // exact capsule bounds, tip lengths and connected bridges.
            float opening=length(vBirth);
            if(opening>0.0001){
              vec2 aim=vBirth/opening;
              arm=2.0;
              for(int j=0;j<6;j++){
                float s=float(j);
                if(mod(floor(vMask / exp2(s)),2.0)>0.5)continue;
                float initial=s*1.04719755-vOrg.y*6.2831853;
                vec2 base=vec2(cos(initial),sin(initial));
                float lr=aim.x*base.y-aim.y*base.x;
                float signSide=lr>=0.0?1.0:-1.0;
                float theta=initial+signSide*0.58*opening*smoothstep(.20,.98,dot(base,aim));
                vec2 moved=vec2(cos(theta),sin(theta));
                float aMoved=dot(vC,moved);
                float rMoved=${USTR_PONTA_FRACAO}+.135*(1.0-smoothstep(.28,.71,aMoved));
                float dMoved=length(vC-moved*clamp(aMoved,0.27,0.88))-rMoved;
                if(dMoved<arm){
                  arm=dMoved;direction=moved;along=aMoved;across=dot(vC,vec2(-moved.y,moved.x));armRadius=rMoved;connected=0.0;
                }
              }
            }
            float contour = mix(rr-R,juntaSuave(soma,arm,0.15),vOrg.x);
            if(contour>0.0)discard;
            vec2 roundSoma=vC / max(0.40,rr);
            vec2 roundArm=clamp(across/armRadius,-1.0,1.0)*vec2(-direction.y,direction.x);
            vec2 detail=mix(roundSoma,roundArm,(1.0-connected)*smoothstep(.28,.60,along));
            q=mix(vC/max(R,0.32)*0.9,detail*0.90,vOrg.x);
          }else{
            if (rr > R) discard; q = vC / max(R, 0.32) * 0.9;
          } }
        if (dot(q, q) > 1.0) discard;
        gl_FragColor = vec4(mix(uFundo, sombraUnidade(q, cor, ativa, vL), vFog), opacidadeUnidade); }` });
  m.userData.min0 = minPx;
  const o = new THREE.Mesh(g, m); o.frustumCulled = false; o.luz = luz; o.aLuz = aL; return o;
}

// (3) tubos: cada segmento vira uma fita voltada para a câmera, com espessura no mundo (W) e mínimo em pixels
function tubos(p0, p1, W, minPx, extra, fragCorpo, vertExtra) {
  const n = p0.length / 3, g = new THREE.InstancedBufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute([0, -1, 0, 1, -1, 0, 1, 1, 0, 0, 1, 0], 3)); g.setIndex([0, 1, 2, 0, 2, 3]);
  g.setAttribute("pa", new THREE.InstancedBufferAttribute(p0, 3)); g.setAttribute("pb", new THREE.InstancedBufferAttribute(p1, 3));
  let decl = ""; for (const [nome, arr, k] of extra) { g.setAttribute(nome, new THREE.InstancedBufferAttribute(arr, k)); decl += `attribute ${k === 1 ? "float" : "vec" + k} ${nome}; `; }
  g.instanceCount = n;
  const m = new THREE.ShaderMaterial({ uniforms: { ...COMUM, W: { value: W }, minPx: { value: minPx }, uT: { value: 0 } },
    vertexShader: `attribute vec3 pa, pb; ${decl} uniform float W, minPx, uPix, uFoco, uT, uMinU, uRU; varying float vFog; ${vertExtra.decl}
      void main(){ vec4 a = modelViewMatrix * vec4(pa, 1.0), b = modelViewMatrix * vec4(pb, 1.0);
        vec2 sa = a.xy / -a.z, sb = b.xy / -b.z; vec2 d = sb - sa; float L = length(d); d = L > 1e-9 ? d / L : vec2(1.0, 0.0);
        vec2 perp = vec2(-d.y, d.x); vec4 mv = mix(a, b, position.x); float px1 = (-mv.z) * uPix;
        float w = max(max(W, 0.1 * max(2.0 * uRU, uMinU * px1)), minPx * px1);   // [R 28/11] Upro com diâmetro mínimo ≈ 1/10 do diâmetro desenhado da Uint
        mv.xy += perp * w * 0.5 * position.y; ${NEVOA} ${vertExtra.corpo} gl_Position = projectionMatrix * mv; }`,
    fragmentShader: `varying float vFog; ${vertExtra.decl.replace(/attribute[^;]*;/g, "")} void main(){ ${fragCorpo} }`,
    transparent: true, depthWrite: false, blending: THREE.AdditiveBlending });
  m.userData.min0 = minPx;
  const o = new THREE.Mesh(g, m); o.frustumCulled = false; return o;
}
const W_UPRO = 0.002;        // espessura desenhada da Upro: 2 µm (processo central da fibra do nervo auditivo no modelo de Rattay et al. 2013)
// (2) partículas luminosas (som, incidências): brilho aditivo, núcleo forte (fótons)
function particulas(n, tam, minPx, corAtiva) {
  const g = new THREE.BufferGeometry(), pos = new Float32Array(n * 3), luz = new Float32Array(n);
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3).setUsage(THREE.DynamicDrawUsage));
  g.setAttribute("luz", new THREE.BufferAttribute(luz, 1).setUsage(THREE.DynamicDrawUsage));
  const m = new THREE.ShaderMaterial({
    uniforms: { ...COMUM, ativa: { value: corAtiva }, tam: { value: tam }, minPx: { value: minPx } },
    vertexShader: `attribute float luz; uniform float tam, minPx, uPix, uFoco; varying float vL, vFog;
      void main(){ vec4 mv = modelViewMatrix * vec4(position, 1.0); vL = luz; ${NEVOA}
        gl_PointSize = luz <= 0.0 ? 0.0 : max(minPx * (0.7 + 0.6 * luz), tam / ((-mv.z) * uPix)); gl_Position = projectionMatrix * mv; }`,
    fragmentShader: `uniform vec3 ativa; varying float vL, vFog;
      void main(){ vec2 c = gl_PointCoord * 2.0 - 1.0; float d2 = dot(c, c); if (d2 > 1.0) discard;
        float a = exp(-d2 * 5.0) + 0.7 * exp(-d2 * 45.0); gl_FragColor = vec4(ativa * vL * a * 1.5 * vFog, 1.0); }`,
    transparent: true, depthWrite: false, blending: THREE.AdditiveBlending });
  m.userData.min0 = minPx;
  const o = new THREE.Points(g, m); o.frustumCulled = false; o.pos = pos; o.luz = luz; return o;
}
function marcar(o) { o.geometry.attributes.position.needsUpdate = true; o.geometry.attributes.luz.needsUpdate = true; }

// ---------- unidades do instante zero ----------
function centrosDe(lista) {
  const pos = [];
  for (const o of lista) { const x = dec(o.x, Int16Array), y = dec(o.y, Int16Array), z = dec(o.z, Int16Array); for (let i = 0; i < x.length; i++) pos.push(x[i] * MM, z[i] * MM, -y[i] * MM); }
  return new Float32Array(pos);
}
const R_UN = 0.225 * MM;    // ponto transdutivo: diâmetro desenhado = 45% do cubo (ilustrativo)
const R_UINT = 0.5 * MM;    // Uint: diâmetro ≈ 1 cubo (corpos de ~18–25 µm no núcleo coclear) [R 27/11: menor ou igual a 1 cubo, não muda o motor]
const R_USTR = 0.42 * MM;   // Ustr: estrela (astrócito); tamanho desenhado, não medido
COMUM.uRU.value = R_UINT;
const pontos = bolas(centrosDe([O.E.pontos, O.D.pontos]), R_UN, 1.6, cor("--ponto"), cor("--excit"));
const ustr = bolas(centrosDe([O.E.ustr, O.D.ustr, ...(O.E.ustr_entrada ? [O.E.ustr_entrada, O.D.ustr_entrada] : [])]), R_USTR, 1.6, cor("--ustr"), undefined, 1);   // Ustr na cóclea e na zona de entrada do núcleo
cena.add(pontos, ustr);

// grade dos cubos (as duas camadas de cubos de cada ouvido: a das Utrd e a das Ustr), visível só de perto
const grade = (() => {
  const v = [], ymin = -694, ymax = 693, zmin = -8, zmax = 7;
  for (const lado of [-1, 1]) {
    const xs = [2498.5, 2499.5, 2500.5].map(a => lado * a * MM);
    const zE = (yy) => -yy * MM, sE = (zz) => zz * MM;      // frequência → cena z; sensibilidade → cena y
    for (const x of xs) for (let s = zmin - 0.5; s <= zmax + 0.5; s++) v.push(x, sE(s), zE(ymin - 0.5), x, sE(s), zE(ymax + 0.5));
    for (let f = ymin - 0.5; f <= ymax + 0.5; f++) {
      for (const x of xs) v.push(x, sE(zmin - 0.5), zE(f), x, sE(zmax + 0.5), zE(f));
      for (let s = zmin - 0.5; s <= zmax + 0.5; s++) v.push(xs[0], sE(s), zE(f), xs[2], sE(s), zE(f));
    }
  }
  const g = new THREE.BufferGeometry(); g.setAttribute("position", new THREE.Float32BufferAttribute(v, 3));
  const m = new THREE.ShaderMaterial({ uniforms: { ...COMUM, cor: { value: cor("--grade") }, alfa: { value: 0 } },
    vertexShader: `uniform float uPix, uFoco; varying float vFog; void main(){ vec4 mv = modelViewMatrix * vec4(position, 1.0); ${NEVOA} gl_Position = projectionMatrix * mv; }`,
    fragmentShader: `uniform vec3 cor; uniform float alfa; varying float vFog; void main(){ gl_FragColor = vec4(cor * 1.6, alfa * vFog); }`,
    transparent: true, depthWrite: false });
  const o = new THREE.LineSegments(g, m); o.frustumCulled = false; return o;
})();
cena.add(grade);

// ---------- posições de referência ----------
const baseY = {}, bandaYc = {};
for (const k of ["E", "D"]) {
  const b = dec(O[k].pontos.banda, Uint8Array), y = dec(O[k].pontos.y, Int16Array), soma = new Float64Array(64), n = new Float64Array(64);
  let ymax = -1e9; for (let i = 0; i < y.length; i++) { soma[b[i]] += y[i]; n[b[i]]++; if (b[i] === 63) ymax = Math.max(ymax, y[i]); }
  baseY[k] = ymax + 1; bandaYc[k] = Array.from(soma, (v, i) => v / n[i]);
}
const zBase = { E: -baseY.E * MM, D: -baseY.D * MM }, zBanda = k => b => -bandaYc[k][b] * MM;
const MIC = { E: new THREE.Vector3(-(meia + 3), 0, zBase.E - 1.5), D: new THREE.Vector3(meia + 3, 0, zBase.D - 1.5) };   // 3 mm para fora só no desenho
const MIC_ESP = new THREE.Vector3(-(meia + 3), 0, 0);    // entrada compacta: no eixo da espiral, 3 mm para fora do ápice (só desenho)
const ALTO = [new THREE.Vector3(-600, 0, 0), new THREE.Vector3(1400, 0, 0)];   // mm: sala da V0.18 (próximo: canal esquerdo; distante: canal direito)
const TAU = dados.bandas_fc_hz.map(f => 3 / (2 * Math.PI * 1.019 * 24.7 * (4.37 * f / 1000 + 1)));   // s, atraso de grupo de cada filtro gamatone (n = 4)
const nivel01 = db => Math.pow(Math.max(0, Math.min(1, (db - 15) / 60)), 0.8);

// nível de cada banda no ouvido (V0.18) + nível total do ouvido, numa textura (130 colunas: E 0–64, D 65–129; 2000 linhas = quadros)
const TEXD = new Uint8Array(130 * NF), TOTAL = { E: new Float32Array(NF), D: new Float32Array(NF) };
["E", "D"].forEach((k, o) => {
  const g = S[k];
  for (let f = 0; f < NF; f++) {
    let pw = 0;
    for (let b = 0; b < 64; b++) { const v = g[f * 64 + b]; TEXD[f * 130 + o * 65 + b] = v; pw += Math.pow(10, v / 255 * meta.som_db_max / 10); }
    const db = 10 * Math.log10(pw + 1e-9); TEXD[f * 130 + o * 65 + 64] = Math.max(0, Math.min(255, Math.round(db / 90 * 255))); TOTAL[k][f] = nivel01(db);
  }
});
const texNivel = new THREE.DataTexture(TEXD, 130, NF, THREE.RedFormat, THREE.UnsignedByteType);
texNivel.unpackAlignment = 1; texNivel.magFilter = texNivel.minFilter = THREE.NearestFilter; texNivel.needsUpdate = true;
// som de uma gravação inteira para os estudos dos braços (motor/som_visual.py): mesma forma e normalização da V0.18, quadros de 10 ms
const SONS = {};
async function carregarSom(nome) {
  if (SONS[nome]) return SONS[nome];
  const mj = await (await fetch(BASE + `som/${nome}.json`, { cache: "no-cache" })).json();
  const r = await fetch(BASE + `som/${nome}.bin`, { cache: "no-cache" }); if (!r.ok) throw new Error(`som/${nome}.bin: HTTP ${r.status}`);
  const buf = new Uint8Array(await r.arrayBuffer()), pega = k => buf.subarray(mj[k].off, mj[k].off + mj[k].n), nf = mj.quadros;
  const tx = new Uint8Array(130 * nf), tot = { E: new Float32Array(nf), D: new Float32Array(nf) };
  [["E", pega("som_esq")], ["D", pega("som_dir")]].forEach(([k, g], o) => { for (let f = 0; f < nf; f++) { let pw = 0;
    for (let b = 0; b < 64; b++) { const v = g[f * 64 + b]; tx[f * 130 + o * 65 + b] = v; pw += Math.pow(10, v / 255 * mj.som_db_max / 10); }
    const db = 10 * Math.log10(pw + 1e-9); tx[f * 130 + o * 65 + 64] = Math.max(0, Math.min(255, Math.round(db / 90 * 255))); tot[k][f] = nivel01(db); } });
  const tex = new THREE.DataTexture(tx, 130, nf, THREE.RedFormat, THREE.UnsignedByteType);
  tex.unpackAlignment = 1; tex.magFilter = tex.minFilter = THREE.NearestFilter; tex.needsUpdate = true;
  return SONS[nome] = { NF: nf, FR: mj.quadro, G: pega("grade_esq"), CAN: pega("canais"), TOTAL: tot, P99: mj.verde_p99 || 255, tex };
}
const arqSom = a => `${a.gravacao.toLowerCase()}-${Math.floor(a.dur)}`;   // arquivo do som da apresentação (som_visual.py)
const PEDIDOS = {};
function pedirSom(nome, aps) {                        // carrega o som da apresentação em curso e libera os que não são dela
  if (PEDIDOS[nome]) return; PEDIDOS[nome] = true;
  carregarSom(nome).then(() => { for (const k of Object.keys(SONS)) if (k !== nome && aps.some(a => arqSom(a) === k)) { SONS[k].tex.dispose(); delete SONS[k]; delete PEDIDOS[k]; } })
    .catch(e => { console.warn(e); delete PEDIDOS[nome]; });
}

// ---------- fios do sinal elétrico ----------
// Um fio do microfone até a base da faixa; ali ele se abre em 64 fios (feixe 8 × 8 rente à borda de baixo da faixa, do lado de fora),
// cada um correndo ao longo da faixa até o centro da sua banda, onde sobe e toca a borda. Brilho = nível da banda no ouvido no instante
// (T − atraso), com o atraso real do filtro proporcional ao trecho percorrido; pulsos só indicam o sentido.
const fios = (() => {
  const P = [], D = [], A = [], ARC = [], COL = [], RAI = [], IDX = [];
  const R = 5, up = new THREE.Vector3(0, 1, 0), ax = new THREE.Vector3(1, 0, 0);
  function tubo(pts, atr, col, raio, arc0) {
    const base = P.length / 3; let arc = arc0;
    for (let i = 0; i < pts.length; i++) {
      const t = (i < pts.length - 1 ? pts[i + 1].clone().sub(pts[i]) : pts[i].clone().sub(pts[i - 1])).normalize();
      const n = new THREE.Vector3().crossVectors(t, Math.abs(t.y) > 0.9 ? ax : up).normalize(), bb = new THREE.Vector3().crossVectors(t, n);
      if (i > 0) arc += pts[i].distanceTo(pts[i - 1]);
      for (let j = 0; j < R; j++) {
        const a = j / R * 2 * Math.PI, d = n.clone().multiplyScalar(Math.cos(a)).addScaledVector(bb, Math.sin(a));
        P.push(pts[i].x, pts[i].y, pts[i].z); D.push(d.x, d.y, d.z); A.push(atr[i]); ARC.push(arc); COL.push(col); RAI.push(raio);
      }
      if (i > 0) for (let j = 0; j < R; j++) { const a0 = base + (i - 1) * R + j, a1 = base + (i - 1) * R + (j + 1) % R, b0 = a0 + R, b1 = a1 + R; IDX.push(a0, b0, a1, a1, b0, b1); }
    }
    return arc;
  }
  ["E", "D"].forEach((k, o) => {
    const lado = LADO[k], m = MIC[k], zb = zBase[k], zB = zBanda(k);
    const p0 = new THREE.Vector3(lado * (meia + 0.11), -0.30, zb - 0.35);            // onde o fio se abre
    const ctl = new THREE.Vector3(lado * (meia + 1.6), -0.8, zb - 1.3), cab = [];
    for (let i = 0; i <= 28; i++) { const t = i / 28; cab.push(new THREE.Vector3().copy(m).multiplyScalar((1 - t) ** 2).addScaledVector(ctl, 2 * t * (1 - t)).addScaledVector(p0, t * t)); }
    const arcCab = tubo(cab, cab.map(() => 0), o * 65 + 64, 0.03, 0);
    for (let b = 0; b < 64; b++) {
      const i8 = b % 8, j8 = b >> 3, bx = lado * (meia + 0.035 + i8 * 0.007), by = -0.205 - j8 * 0.007, zf = zB(b), pts = [], atr = [];
      for (let s = 0; s <= 6; s++) { const t = s / 6; pts.push(new THREE.Vector3(p0.x + (bx - p0.x) * t, p0.y + (by - p0.y) * t, p0.z + (zb - p0.z) * t)); atr.push(0); }
      const L = Math.max(0.05, zf - zb), nS = Math.max(2, Math.ceil(L / 0.2));
      for (let s = 1; s <= nS; s++) { const u = s / nS; pts.push(new THREE.Vector3(bx, by, zb + L * u)); atr.push(TAU[b] * u); }
      for (let s = 1; s <= 6; s++) { const t = s / 6, e = t * t * (3 - 2 * t); pts.push(new THREE.Vector3(bx + (lado * meia - bx) * e, by + (-0.17 - by) * e, zf + 0.12 * t)); atr.push(TAU[b]); }
      tubo(pts, atr, o * 65 + b, 0.0025, arcCab);
    }
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(P, 3)); g.setAttribute("dir", new THREE.Float32BufferAttribute(D, 3));
  g.setAttribute("atraso", new THREE.Float32BufferAttribute(A, 1)); g.setAttribute("arco", new THREE.Float32BufferAttribute(ARC, 1));
  g.setAttribute("coluna", new THREE.Float32BufferAttribute(COL, 1)); g.setAttribute("raio", new THREE.Float32BufferAttribute(RAI, 1)); g.setIndex(IDX);
  const m = new THREE.ShaderMaterial({
    uniforms: { ...COMUM, cor: { value: cor("--eletrico") }, tex: { value: texNivel }, uT: { value: 0 }, uTv: { value: 0 }, quadro: { value: FR }, nq: { value: NF }, minPx: { value: 1.2 }, ativo: { value: 1 } },
    vertexShader: `attribute vec3 dir; attribute float atraso, arco, coluna, raio; uniform sampler2D tex; uniform float uT, uTv, quadro, nq, minPx, uPix, uFoco, ativo;
      varying float vB, vFog;
      void main(){ vec4 c = modelViewMatrix * vec4(position, 1.0); float r = max(raio, 0.5 * minPx * (-c.z) * uPix);
        vec4 mv = modelViewMatrix * vec4(position + dir * r, 1.0);
        float f = clamp(floor((uT - atraso) / quadro), 0.0, nq - 1.0);
        float v = texture2D(tex, vec2((coluna + 0.5) / 130.0, (f + 0.5) / nq)).r;
        float lvl = pow(clamp((v * 90.0 - 15.0) / 60.0, 0.0, 1.0), 0.8);
        float ph = fract(arco / 0.8 - uTv * 5.0 / 0.8); float dash = exp(-pow((ph - 0.5) * 5.0, 2.0));
        vB = ativo * lvl * (0.22 + 1.1 * dash); ${NEVOA} gl_Position = projectionMatrix * mv; }`,
    fragmentShader: `uniform vec3 cor; varying float vB, vFog; void main(){ gl_FragColor = vec4(cor * (0.03 + 0.45 * vB) * vFog, 1.0); }`,
    transparent: true, depthWrite: false, blending: THREE.AdditiveBlending });
  m.userData.min0 = 1.2;
  const o = new THREE.Mesh(g, m); o.frustumCulled = false; o.tubo = tubo; return o;
})();
cena.add(fios);
// fios do ouvido E até uma espiral (entrada compacta): do microfone a um ponto no eixo, depois um fio por banda até o centro da banda
function fiosEspiral(ancora,atlas=null) {                            // ancora: Float32Array 64 × 3 (cena), centro das origens de cada banda
  const P = [], D = [], A = [], ARC = [], COL = [], RAI = [], IDX = [], R = 5, up = new THREE.Vector3(0, 1, 0), ax = new THREE.Vector3(1, 0, 0);
  function tubo(pts, atr, col, raio, arc0) {
    const base = P.length / 3; let arc = arc0;
    for (let i = 0; i < pts.length; i++) {
      const t = (i < pts.length - 1 ? pts[i + 1].clone().sub(pts[i]) : pts[i].clone().sub(pts[i - 1])).normalize();
      const n = new THREE.Vector3().crossVectors(t, Math.abs(t.y) > 0.9 ? ax : up).normalize(), bb = new THREE.Vector3().crossVectors(t, n);
      if (i > 0) arc += pts[i].distanceTo(pts[i - 1]);
      for (let j = 0; j < R; j++) { const a = j / R * 2 * Math.PI, d = n.clone().multiplyScalar(Math.cos(a)).addScaledVector(bb, Math.sin(a));
        P.push(pts[i].x, pts[i].y, pts[i].z); D.push(d.x, d.y, d.z); A.push(atr[i]); ARC.push(arc); COL.push(col); RAI.push(raio); }
      if (i > 0) for (let j = 0; j < R; j++) { const a0 = base + (i - 1) * R + j, a1 = base + (i - 1) * R + (j + 1) % R, b0 = a0 + R, b1 = a1 + R; IDX.push(a0, b0, a1, a1, b0, b1); }
    }
    return arc;
  }
  let cx = 0; for (let b = 0; b < 64; b++) cx = Math.min(cx, ancora[3 * b]);
  const m = atlas?new THREE.Vector3(...atlas.mic):MIC_ESP,
    p0 = atlas?new THREE.Vector3(...atlas.hub):new THREE.Vector3(cx - 0.6, 0, 0),
    ctl = atlas?new THREE.Vector3(...atlas.ctrl):new THREE.Vector3((m.x + p0.x) / 2, -0.5, m.z * 0.4), cab = [];
  for (let i = 0; i <= 28; i++) { const t = i / 28; cab.push(new THREE.Vector3().copy(m).multiplyScalar((1 - t) ** 2).addScaledVector(ctl, 2 * t * (1 - t)).addScaledVector(p0, t * t)); }
  const off=atlas?.ear===1?65:0;
  const arcCab = tubo(cab, cab.map(() => 0), off+64, 0.03, 0);
  for (let b = 0; b < 64; b++) {
    const q = new THREE.Vector3(ancora[3 * b], ancora[3 * b + 1], ancora[3 * b + 2]),
      c1 = atlas?new THREE.Vector3(...atlas.controls[b]):new THREE.Vector3(p0.x + 0.3, q.y * 0.5, q.z * 0.5), pts = [], atr = [];
    for (let s = 0; s <= 16; s++) { const t = s / 16; pts.push(new THREE.Vector3().copy(p0).multiplyScalar((1 - t) ** 2).addScaledVector(c1, 2 * t * (1 - t)).addScaledVector(q, t * t)); atr.push(atlas?0:TAU[b] * t); }
    tubo(pts, atr, off+b, 0.0025, arcCab);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(P, 3)); g.setAttribute("dir", new THREE.Float32BufferAttribute(D, 3));
  g.setAttribute("atraso", new THREE.Float32BufferAttribute(A, 1)); g.setAttribute("arco", new THREE.Float32BufferAttribute(ARC, 1));
  g.setAttribute("coluna", new THREE.Float32BufferAttribute(COL, 1)); g.setAttribute("raio", new THREE.Float32BufferAttribute(RAI, 1)); g.setIndex(IDX);
  const material=atlas?fios.material.clone():fios.material;
  if(atlas){
    for(const k of ["uPix","uFoco"])material.uniforms[k]=COMUM[k];
    material.userData.min0=1.05;material.uniforms.minPx.value=1.05;
    material.uniforms.ativo.value=0;
    material.fragmentShader=material.fragmentShader.replace("0.03 + 0.45 * vB",atlas.historico?"0.055 + 1.15 * vB":"0.115 + 1.20 * vB");
  }
  const o = new THREE.Mesh(g, material); o.frustumCulled = false; o.visible = Boolean(atlas);
  if(!atlas)cena.add(o);return o;
}

// microfones (acendem com o nível total do ouvido) e alto-falantes (referência)
const mics = bolas(new Float32Array([MIC.E.x, MIC.E.y, MIC.E.z, MIC.D.x, MIC.D.y, MIC.D.z]), 0.7, 3, new THREE.Color(0.55, 0.6, 0.62), cor("--eletrico"));
const altos = bolas(new Float32Array([...ALTO[0].toArray(), ...ALTO[1].toArray()]), 30, 4, new THREE.Color(0.35, 0.38, 0.4), cor("--som"));
mics.material.uniforms.semNevoa.value = 1; altos.material.uniforms.semNevoa.value = 1;   // referências da demonstração: não somem na névoa do zoom
cena.add(mics, altos);

// ---------- som: ondas esféricas que se expandem a partir de cada alto-falante ----------
// Duas populações por alto-falante: perto do robô (densa, cristas a cada 16 mm) e no caminho todo (rala, a cada 40 mm, cone largo).
// Cada partícula fica numa crista e anda para fora com ela; o brilho é o nível do canal no instante em que a crista saiu.
const CV = 60, NW = 24000;
const dMic = [ALTO[0].distanceTo(MIC.E), ALTO[1].distanceTo(MIC.D)], micX = [MIC.E.x, MIC.D.x];
const wDir = new Float32Array(NW * 3), wFase = new Float32Array(NW), wR0 = new Float32Array(NW), wSpan = new Float32Array(NW), wPeso = new Float32Array(NW);
for (let i = 0; i < NW; i++) {
  const c = i % 2, perto = ((i >> 1) % 10) < 7, m = c ? MIC.D : MIC.E;
  const alvo = perto ? new THREE.Vector3(m.x, (Math.random() * 2 - 1) * 60, m.z + (Math.random() * 2 - 1) * 70)
                     : new THREE.Vector3(400 * (Math.random() * 2 - 1), (Math.random() * 2 - 1) * 420, (Math.random() * 2 - 1) * 520);
  const d = alvo.sub(ALTO[c]).normalize(); wDir.set([d.x, d.y, d.z], 3 * i);
  const lam = perto ? 16 : 40; wR0[i] = perto ? dMic[c] - 170 : 40; wSpan[i] = perto ? 175 : dMic[c] - 30;
  wFase[i] = Math.floor(Math.random() * (wSpan[i] / lam)) * lam + (Math.random() - 0.5) * (perto ? 1.5 : 3);
  wPeso[i] = perto ? 0.32 : 0.22;
}
const ondas = particulas(NW, 0.3, 1.6, cor("--som")); cena.add(ondas);
let Tv = 0;   // relógio visual (avança com a velocidade escolhida)
function moverOndas(Tl = T, F = null) {                 // F: som de uma gravação inteira (estudos dos braços); null = V0.18
  const nf = F ? F.NF : NF, fr_ = F ? F.FR : FR, can = F ? F.CAN : CAN;
  const P = ondas.pos, L = ondas.luz;
  for (let i = 0; i < NW; i++) {
    const c = i % 2, r = wR0[i] + ((wFase[i] + CV * Tv) % wSpan[i] + wSpan[i]) % wSpan[i];
    const x = ALTO[c].x + wDir[3 * i] * r, y = ALTO[c].y + wDir[3 * i + 1] * r, z = ALTO[c].z + wDir[3 * i + 2] * r;
    P[3 * i] = x; P[3 * i + 1] = y; P[3 * i + 2] = z;
    if (c === 0 ? x > micX[0] : x < micX[1]) { L[i] = 0; continue; }       // a onda para no plano do microfone
    if(F?.foraDaCabeca&&!F.foraDaCabeca(x,y,z)){L[i]=0;continue;}
    const f = Math.min(nf - 1, Math.max(0, Math.floor(Tl / fr_ - (r - dMic[c]) / CV / fr_)));
    L[i] = (F && F.silencio) ? 0 : nivel01(can[c * nf + f] / 255 * 90) * wPeso[i] * (F && F.escala || 1);
  }
  marcar(ondas);
}

const rotulos = [];
function rotulo(texto, x, y, z, ate = Infinity, cls = "") {
  const d = document.createElement("div"); d.textContent = texto;
  d.style.cssText = `position:absolute;font:500 13px var(--corpo);color:${cls || "var(--apagado)"};text-shadow:0 0 6px #000;pointer-events:none;transform:translate(-50%,-50%);white-space:nowrap`;
  palco.appendChild(d); const r = { d, v: new THREE.Vector3(x, y, z), ate, w: texto.length * 7.5 + 10 }; rotulos.push(r); return r;
}
function tamanho() {
  const w = palco.clientWidth, h = palco.clientHeight, pr = render.getPixelRatio(); if (!w || !h) return;
  render.setSize(w, h, false); composer.setPixelRatio(pr); composer.setSize(w, h);
  camera.aspect = w / h; camera.updateProjectionMatrix();
  COMUM.uPix.value = 2 * Math.tan(THREE.MathUtils.degToRad(camera.fov / 2)) / (h * pr);
  COMUM.uMinU.value = 1.5 * pr;
  cena.traverse(o => { const m = o.material; if (m && m.userData && m.userData.min0 !== undefined && m.uniforms.minPx) m.uniforms.minPx.value = m.userData.min0 * pr; });   // mínimo em pixels de tela, também em telas densas
}
function quadroV19(modoMapa=false, somExterno=null, brilhoAuditivo=0) {
  const tmp = new THREE.Vector3();
  ctrl.update();
  const dist = camera.position.distanceTo(ctrl.target);
  const near = Math.max(0.000005,dist/500);
  const far = Math.max(6000,dist * 4000);
  if(near!==camera.near || far!==camera.far){camera.near=near;camera.far=far;camera.updateProjectionMatrix();}
  // Exterior landmarks remain available at overview scale; at inspection scale
  // they must not overlap the cochlea or flood it with bloom.
  const exterior = !(dist<13 && Math.abs(ctrl.target.x)<95 &&
    Math.abs(ctrl.target.y)<35 && Math.abs(ctrl.target.z)<55);
  mics.visible=altos.visible=!modoMapa&&exterior;
  const p=camera.position;
  ondas.visible=modoMapa?Boolean(somExterno?.(p.x,p.y,p.z)):exterior;
  bloom.strength=modoMapa?.17+.42*brilhoAuditivo:.7*THREE.MathUtils.smoothstep(dist,1,35);
  COMUM.uFoco.value = dist;
  composer.render();
  const w = palco.clientWidth, h = palco.clientHeight, postos = [];
  for (const r of rotulos) {
    tmp.copy(r.v).project(camera);
    let vis = !r.oculto && tmp.z >= -1 && tmp.z < 1 && Math.abs(tmp.x) < 1.05 && Math.abs(tmp.y) < 1.05 && camera.position.distanceTo(r.v) <= r.ate && (exterior || !r.d.textContent.match(/^(Fonte sonora|Microfone)/));
    const x = (tmp.x + 1) / 2 * w, y = (1 - tmp.y) / 2 * h;
    if (vis) for (const p of postos) if (Math.abs(p.x - x) < (p.w + r.w) / 2 && Math.abs(p.y - y) < 15) { vis = false; break; }
    r.d.style.display = vis ? "" : "none";
    if (vis) { r.d.style.left = x + "px"; r.d.style.top = y + "px"; postos.push({ x, y, w: r.w }); }
  }
}
return {THREE, cena, camera, ctrl, ajustarSensibilidadeCamera, zoomSdomDaCamera, sombraUnidade:SOMBRA_UNIDADE, cor, bolas, tubos, particulas, marcar, W_UPRO,
 dados, MM, R_UINT, R_USTR, R_UN, LADO, meia, mics, altos, ALTO, MIC, MIC_ESP,
 fios, fiosEspiral, moverOndas, nivel01, pontos, ustr, grade, rotulo, tamanho, quadroV19,
 tempo(t){ Tv=t;T=t; }, canvas:render.domElement};
}

