import {montarSubfeixes} from "./subfeixes-contagem-v205.js?v=3";
import {lotesUpro,pontaDaAbertura} from "./quando-bifurca.mjs?v=1";
import {materialFeixe} from "./feixe-organico.js?v=v204";
import {pontoNoPlano} from "./cornetas-feixe.js?v=5";
import {fatorRaio204,suave204} from "./perfil-organico-v204.mjs";
const q=(p,i)=>[p.xyz[3*i],p.xyz[3*i+1],p.xyz[3*i+2]];
const m=(a,b,t)=>a+(b-a)*t;
function borda(t,lista,sinal){
  let extremo=-Infinity;
  for(const p of lista){
    const a=p.tempos,n=a.length;if(t<a[0])continue;
    let lo=0,hi=n;while(lo+1<hi){const k=(lo+hi)>>>1;if(a[k]<=t)lo=k;else hi=k;}
    const x=hi===n?p.xyz[3*lo]:m(p.xyz[3*lo],p.xyz[3*hi],(t-a[lo])/(a[hi]-a[lo]));
    extremo=Math.max(extremo,x*sinal);
  }
  return Number.isFinite(extremo)?extremo*sinal:null;
}
function guias(grupos,lado,feixe,ultimo){
  const f=Array.from({length:64},()=>[]);
  for(const g of grupos)if(g.lado===lado)for(const p of g.trilhas)f[p.faixa].push(p);
  return f.flatMap(lista=>{
    const s=feixe.sinal;
    // Uma pele por faixa, só onde pelo menos um trajeto atinge sua zona.
    const max=p=>p.xyz.at(-3)*s;
    const rep=lista.reduce((a,b)=>a===null||max(b)>max(a)?b:a,null);
    if(!rep||rep.tempos.length<2||max(rep)<feixe.bulbo*s)return [];
    const passo=.040,n=1+Math.ceil(ultimo/passo),lider=new Float32Array(n);lider.fill(-Infinity);
    const liberado=new Float32Array(n);liberado.fill(-Infinity);
    const lotes=lotesUpro(lista), gate=new Map(lotes.flatMap(g=>g.grupo.map(p=>[p,g.tempo])));
    for(const p of lista)for(let j=0;j<p.tempos.length;j++){
      const ta=p.tempos[j],tb=p.tempos[j+1]??ta,x=p.xyz[3*j]*s;
      const ini=Math.ceil(ta/passo),fim=Math.min(n-1,Math.floor(tb/passo));
      for(let k=ini;k<=fim;k++){
        const v=j+1<p.tempos.length?m(x,p.xyz[3*(j+1)]*s,(k*passo-ta)/(tb-ta)):x;
        lider[k]=Math.max(lider[k],v);
        if(k*passo>=gate.get(p))liberado[k]=Math.max(liberado[k],v);
      }
      const k=Math.min(n-1,Math.ceil(tb/passo));if(j+1===p.tempos.length){lider[k]=Math.max(lider[k],x);
        if(gate.has(p)){const v=Math.max(k,Math.ceil(gate.get(p)/passo));if(v<n)liberado[v]=Math.max(liberado[v],x);}}
    }
    for(let k=1;k<n;k++){lider[k]=Math.max(lider[k-1],lider[k]);liberado[k]=Math.max(liberado[k-1],liberado[k]);}
    const tempos=lotes.map(g=>g.tempo).sort((a,b)=>a-b);
    const nasceu=lista.reduce((t,p)=>Math.min(t,p.tempos[0]),Infinity);
    return [{nasceu,abertura:tempos[0]??Infinity,temposLotes:tempos,frenteContada(t){
      const x=liberado[Math.min(n-1,Math.max(0,Math.floor(t/passo)))];return x;
    },faixa:rep.faixa,saiu:rep.saiu,points:Array.from(rep.tempos,(t,i)=>[t,...q(rep,i)]),
      frente(t){const x=lider[Math.min(n-1,Math.max(0,Math.floor(t/passo)))];
        return Number.isFinite(x)?s*x:borda(t,lista,s);}}];
  });
}
function folha(T,f,porto,path){
  const s=f.sinal,a=porto.root[0],b=path.points.at(-1)[1];
  if((b-a)*s<=.001)return null;
  const borda=porto.borda,n=borda.length,R=(porto.raioFolha??porto.raioSubfeixe??.15)*.74;
  const verts=[],tri=[],alpha=[],steps=35;
  for(let i=0;i<=steps;i++){
    const u=i/steps,x=m(a,b,u),p=pontoNoPlano(path.points,x,s),c=porto.visual(x,p[1],p[2]);
    // A primeira seção usa os mesmos vértices da abertura do pai.
    const vert0=Math.atan2(borda[0][2]-porto.root[2],borda[0][1]-porto.root[1]);
    for(let j=0;j<n;j++){
      const a0=vert0+s*2*Math.PI*j/n, r=R*fatorRaio204(u,false), w=suave204(u/.44);
      verts.push(m(borda[j][0],x,w),m(borda[j][1]+c[1]-porto.root[1],c[1]+r*Math.cos(a0),w),
                 m(borda[j][2]+c[2]-porto.root[2],c[2]+r*Math.sin(a0),w));
      alpha.push(.90);
      if(i){const k=(i-1)*n+j,k1=(i-1)*n+(j+1)%n;
        if(s>0)tri.push(k,k1,k+n,k1,k1+n,k+n);else tri.push(k,k+n,k1,k1,k+n,k1+n);}
    }
  }
  const geom=new T.BufferGeometry(),mat=materialFeixe(T,{brilho204:.100});
  geom.setAttribute("position",new T.Float32BufferAttribute(verts,3));
  geom.setAttribute("aAlpha",new T.Float32BufferAttribute(alpha,1));geom.setIndex(tri);geom.computeVertexNormals();
  mat.uniforms.ponta204={value:a*s};
  mat.vertexShader="varying float uX;\n"+mat.vertexShader.replace("void main(){","void main(){uX=position.x;");
  mat.fragmentShader="varying float uX;uniform float ponta204;\n"+mat.fragmentShader.replace("void main(){",
    "void main(){if(uX*"+(s===1?"1.0":"-1.0")+">ponta204)discard;");
  const obj=new T.Mesh(geom,mat);obj.name="Invólucro visual por faixa "+path.faixa;
  return {obj,b,a};
}
function trilhasGPU(T,g,tempo){
  const n=g.trilhas.reduce((x,p)=>x+p.tempos.length-1,0),N=g.trilhas.length;
  const ini=new Float32Array(n*6),fim=new Float32Array(n*6),time=new Float32Array(n*4),e=new Uint8Array(n*2);
  const origem=new Float32Array(N*3),nasc=new Float32Array(N);let k=0;
  for(const [j,t] of g.trilhas.entries()){
    origem.set(t.xyz.subarray(0,3),j*3);nasc[j]=t.tempos[0];
    for(let i=1;i<t.tempos.length;i++,k++){
      const a=t.xyz.subarray((i-1)*3,i*3),b=t.xyz.subarray(i*3,(i+1)*3);
      ini.set(a,6*k);ini.set(a,6*k+3);fim.set(b,6*k);fim.set(b,6*k+3);
      time.set([t.tempos[i-1],t.tempos[i],t.tempos[i-1],t.tempos[i]],4*k);e[k*2+1]=1;
    }
  }
  const geo=new T.BufferGeometry(),p=new T.BufferGeometry();
  for(const [name,a,stride] of [["position",fim,3],["inicio",ini,3],["intervalo",time,2],["extremidade",e,1]])geo.setAttribute(name,new T.BufferAttribute(a,stride));
  p.setAttribute("position",new T.BufferAttribute(origem,3));p.setAttribute("nasc",new T.BufferAttribute(nasc,1));
  const props={uniforms:{tempo},transparent:true,depthWrite:false,
    fragmentShader:"varying float vivo;void main(){if(vivo<.5)discard;gl_FragColor=vec4(.16,.79,1.,.18);}"};
  const linha=new T.LineSegments(geo,new T.ShaderMaterial({...props,
    vertexShader:"uniform float tempo;attribute vec3 inicio;attribute vec2 intervalo;attribute float extremidade;varying float vivo;void main(){float f=clamp((tempo-intervalo.x)/(intervalo.y-intervalo.x),0.,1.);vivo=step(intervalo.x,tempo);gl_Position=projectionMatrix*modelViewMatrix*vec4(mix(inicio,position,extremidade*f),1.);}"}));
  const pontos=new T.Points(p,new T.ShaderMaterial({...props,
    vertexShader:"uniform float tempo;attribute float nasc;varying float vivo;void main(){vivo=step(nasc,tempo);gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);gl_PointSize=1.8;}"}));
  const grupo=new T.Group();linha.frustumCulled=false;grupo.add(linha,pontos);return grupo;
}
// Thin returns to the recorded origins, on the neural side only. Unlike
// the electrical cable, these are sampled from the existing UVIS guides.
function raiosCocleares(T,paths,pele,sinal,tempo){
  const start=pele.f.perfil[0].x*sinal,fadeEnd=start+1.34;
  const P=[],N=[],B=[],alive=[],idx=[];
  const material=new T.ShaderMaterial({uniforms:{tempo},transparent:true,depthWrite:false,
    vertexShader:"attribute float brilho;attribute float instante; varying vec2 faixa; varying vec3 n,v;void main(){faixa=vec2(brilho,instante);vec4 q=modelViewMatrix*vec4(position,1.);n=normalMatrix*normal;v=-q.xyz;gl_Position=projectionMatrix*q;}",
    fragmentShader:"uniform float tempo;varying vec2 faixa;varying vec3 n,v;void main(){if(faixa.y>tempo)discard;float rim=1.-abs(dot(normalize(n),normalize(v)));gl_FragColor=vec4(mix(vec3(.09,.46,.64),vec3(.52,.91,1.),.35+.4*rim),faixa.x);}"});
  const eixo=pele.f.perfil[0],lados=6;
  let trajetos=0;
  for(const path of paths){
    const linha=[];
    for(let i=0;i<path.points.length;i++){
      const q=path.points[i],x=q[1]*sinal;
      if(x<fadeEnd){linha.push(q);continue;}
      if(linha.length){const p=linha.at(-1),a=p[1]*sinal,b=x;
        if(b>a)linha.push(p.map((v,k)=>m(v,q[k],(fadeEnd-a)/(b-a))));}
      break;
    }
    if(linha.length<2)continue;
    trajetos++;
    const base=P.length/3;
    for(let j=0;j<linha.length;j++){
      const q=linha[j], u=Math.max(0,Math.min(1,(q[1]*sinal-start)/(fadeEnd-start))), v=u*u*(3-2*u);
      const rad=.034+.020*Math.sin(Math.PI*u),alpha=.92*(1-v);
      for(let k=0;k<lados;k++){
        const a=2*Math.PI*k/lados,cy=Math.cos(a),cz=Math.sin(a);
        P.push(q[1],m(q[2],eixo.y,v*.52)+cy*rad,m(q[3],eixo.z,v*.52)+cz*rad);
        N.push(0,cy,cz);B.push(alpha);alive.push(q[0]);
        if(j){const a=base+(j-1)*lados+k,b=base+(j-1)*lados+(k+1)%lados;
          if(sinal>0)idx.push(a,b,a+lados,b,b+lados,a+lados);
          else idx.push(a,a+lados,b,b,a+lados,b+lados);}
      }
    }
  }
  const g=new T.BufferGeometry();
  g.setAttribute("position",new T.Float32BufferAttribute(P,3));
  g.setAttribute("normal",new T.Float32BufferAttribute(N,3));
  g.setAttribute("brilho",new T.Float32BufferAttribute(B,1));
  g.setAttribute("instante",new T.Float32BufferAttribute(alive,1));
  g.setIndex(idx);const o=new T.Mesh(g,material);
  o.name="Origens por faixa → pele de Cpros";o.userData.trajetos=trajetos;return o;
}

export function criarCamadaUpros(T,pai,registro,feixes,mostrarReferencia,pele=null){
  const adaptativas=[];
  const organico=new T.Group(),trilhas=new T.Group(),tempo={value:0},arvores=[];
  let ouvido=null,interno=false,preparou=false,porContagem=true;
  let contagem={abertas:0,antecipadas:0,lotes:0};
  for(const [lado,f] of feixes.entries()){
    const group=new T.Group();organico.add(group);
    if(pele){
      const mesh=pele(T,registro.grupos.filter(g=>g.lado===lado).flatMap(g=>g.trilhas),tempo,f);
      if(mesh)group.add(mesh);
      adaptativas.push({lado,group});
      continue;
    }
    const paths=guias(registro.grupos,lado,f,registro.ultimo), nasFolhas=new Map();
    if(!paths.length)continue;
    const profundidade=(mesh,parent)=>{const mat=mesh.material.clone();mat.colorWrite=false;mat.transparent=false;mat.depthWrite=true;mat.uniforms=mesh.material.uniforms;
      const o=new T.Mesh(mesh.geometry,mat);o.frustumCulled=false;parent.add(o);return o;};
    const a=montarSubfeixes(T,f,paths,{parent:group,profundidade,perfil204:true});
    if(a.pele){
      const juncoes=raiosCocleares(T,paths,a.pele,f.sinal,tempo);group.add(juncoes);
      group.userData.juncoesCocleares=juncoes.userData.trajetos;
    }
    for(const [path,porto] of a.folhas){
      const m=folha(T,f,porto,path);
      if(m){m.obj.visible=false;group.add(m.obj);nasFolhas.set(porto,m);}
    }
    arvores.push({lado,group,a,f,nasFolhas});
  }
  pai.add(organico,trilhas);
  function pintar(t){
    tempo.value=t;contagem={abertas:0,antecipadas:0,lotes:0};
    for(const {lado,group,a,f,nasFolhas} of arvores){
      const ativo=!interno&&(ouvido===null||lado===ouvido);
      group.visible=ativo;
      if(a.pele?.f?.malha)a.pele.f.malha.visible=ativo;
      for(const [porto,m] of nasFolhas){
        if(!porContagem){
          const p=porto.path.frente(t);
          m.obj.visible=ativo&&p!==null&&(p-m.a)*f.sinal>0;
          if(m.obj.visible)m.obj.material.uniforms.ponta204.value=Math.min(p*f.sinal,m.b*f.sinal);
        }else m.obj.visible=false;
      }
      if(porContagem){
        // Update the parents before deciding if a leaf can be drawn without floating.
        contagem.antecipadas+=a.atualizar(t,ativo,()=>false,true);
        for(const [porto,m] of nasFolhas){
          const {path,grupo}=porto,sg=f.sinal,base=m.a*sg,parent=grupo.ancestro?.filme;
          const conectada=!parent||(parent.malha.visible&&parent.malha.material.uniforms.uPonta.value>=base-.08);
          const frente=path.frenteContada(t);
          const x=pontaDaAbertura(t,Math.max(grupo.quando,path.abertura),frente,base,m.b*sg);
          m.obj.visible=ativo&&conectada&&x>base;
          if(m.obj.visible){m.obj.material.uniforms.ponta204.value=x;contagem.abertas++;if(frente<=base)contagem.antecipadas++;}
          if(ativo)contagem.lotes+=path.temposLotes.filter(s=>s<=t).length;
        }
      }
      a.atualizar(t,ativo,p=>nasFolhas.get(p)?.obj.visible===true,porContagem);
    }
    for(const {lado,group} of adaptativas)group.visible=!interno&&(ouvido===null||lado===ouvido);
    trilhas.visible=interno;
    for(const g of trilhas.children)g.visible=ouvido===null||g.userData.lado===ouvido;
  }
  mostrarReferencia(true);
  for(const f of feixes)f.malha.visible=false;
  return {ativarContagem(on){porContagem=Boolean(on)&&!pele;pintar(tempo.value);},
    estadoContagem(){return {...contagem,ativa:porContagem,juncoesCocleares:arvores.map(x=>x.group.userData.juncoesCocleares??0)};},setTempo(t){pintar(Math.max(0,t));},
    setOuvido(n){ouvido=n;pintar(tempo.value);},
    mostrarTrilhas(on){interno=Boolean(on);
      if(interno&&!preparou){
        for(const a of registro.grupos)if(a.trilhas.length){
          const o=trilhasGPU(T,a,tempo);o.userData.lado=a.lado;trilhas.add(o);
        }
        preparou=true;
      }
      pintar(tempo.value);
    },
    dispose(){for(const {a} of arvores)a.restaurar();
      for(const f of feixes)f.malha.visible=true;
      mostrarReferencia(true);
      for(const g of [organico,trilhas]){g.removeFromParent();g.traverse(o=>{o.geometry?.dispose();o.material?.dispose();});}}
  };
}
