import {eixosNucleo,ustrIniciais,ustrVisiveis,USTR_RAIO_MM} from "./ustr-iniciais.js";
import {feixeCoclear,RAIO_CPRO_EXTERNO_MM as outer,RAIO_CPRO_INTERNO_MM as inner} from "./feixe-coclear.js?v=circular1";
import {secoesCpro,anelCpro} from "./canais-cpro.js?v=circular1";
import {placeCochlea,entradaCoclear,bordasEspiral} from "./geometria-coclear.js?v=3";
// Atlas fallback: project the same dHCP surfaces without a WebGL context.
export function mapaSdom2D(palco, canvas) {
  const ctx=canvas.getContext("2d");
  const anatomy=document.createElement("canvas"), ink=anatomy.getContext("2d");
  if(!ctx||!ink)return null;
  let bands, doses=null, wireLevels=null, frames=0, lastFrame=-1, cables=[], outlines=[];
  let data, population=[], cochleae=[], bundles=[], mesh=[], enabled=false, showRegions=true, detail=false, zoom=1, frame=0;
  canvas.setAttribute("role","img");
  canvas.setAttribute("aria-label","Projeção do mapa do SDOM com escala em milímetros");
  const colors={frontal:[87,169,180],parietal:[167,139,213],temporal:[227,162,117],
    occipital:[121,173,136],insula:[184,129,160],cingulo:[178,138,114],profundo:[121,151,187],
    talamo:[177,162,113],tronco:[198,185,170],ventriculos:[102,138,189]};
  const decode=(s,C)=>new C(Uint8Array.from(atob(s),c=>c.charCodeAt(0)).buffer);
  function draw(){
    frame=0;
    if(!enabled||!data)return;
    const w=palco.clientWidth,h=palco.clientHeight;if(!w||!h)return;
    const dpr=Math.min(devicePixelRatio||1,1.5);
    if(canvas.width!==Math.round(w*dpr)||canvas.height!==Math.round(h*dpr)){
      canvas.width=Math.round(w*dpr);canvas.height=Math.round(h*dpr);
    }
    ctx.setTransform(dpr,0,0,dpr,0,0);
    ctx.fillStyle="#050a0d";ctx.fillRect(0,0,w,h);
    // One mm projects to the same length along both axes of this orthographic view.
    const scale=(detail?Math.min(w/94,h/59):Math.min(w/139,h/136))*zoom;
    const targetZ=detail?4:24, a=.38, b=.18;
    const ca=Math.cos(a),sa=Math.sin(a),cb=Math.cos(b),sb=Math.sin(b);
    function project(x,y,z){const u=ca*x+sa*y, d=-sa*x+ca*y;
      return [w/2+u*scale,h*.47-((z-targetZ)*cb-d*sb)*scale,d*cb+(z-targetZ)*sb];}
    const path=(points,stroke,width=1)=>{
      if(!points.length)return;
      ctx.beginPath();ctx.moveTo(points[0][0],points[0][1]);
      for(const q of points.slice(1))ctx.lineTo(q[0],q[1]);ctx.strokeStyle=stroke;ctx.lineWidth=width;ctx.stroke();
    };
    const label=(text,x,y,c="#cbdce6")=>{ctx.font="500 11px system-ui";ctx.textAlign="center";
      ctx.fillStyle=c;ctx.fillText(text,x,y);};
    if(!detail){
      const rim=[];
      for(let i=0;i<=80;i++){
        const q=2*Math.PI*i/80;
        rim.push(project(Math.cos(q)*56,0,Math.max(-23,19+Math.sin(q)*64)));
      }
      path(rim,"#8dafc26c");
      for(const [i,p] of data.pavilions_mm.entries()){
        const [x,y,z]=p,sign=i?1:-1,arc=[];
        for(let j=0;j<=32;j++){const t=Math.PI*j/32;arc.push(project(x+sign*5.5*Math.sin(t),y,z+9*Math.cos(t)));}
        path(arc,"#8dafc28a");
      }
    }
    if(showRegions){
      if(anatomy.width!==canvas.width||anatomy.height!==canvas.height){
        anatomy.width=canvas.width;anatomy.height=canvas.height;
      }
      ink.setTransform(dpr,0,0,dpr,0,0);
      ink.clearRect(0,0,w,h);
      const tris=[];
      for(const part of mesh){
        if(detail && part.id!=="tronco")continue;
        const pos=new Array(part.vertices.length/3),q=data.mesh_quantum_mm;
        for(let i=0;i<pos.length;i++)pos[i]=project(part.vertices[i*3]*q,part.vertices[i*3+1]*q,part.vertices[i*3+2]*q);
        const c=colors[part.id];
        for(let j=0;j<part.index.length;j+=3){
          const A=pos[part.index[j]], B=pos[part.index[j+1]], C=pos[part.index[j+2]];
          const dx=B[0]-A[0],dy=B[1]-A[1],dz=(B[2]-A[2])*scale;
          const ex=C[0]-A[0],ey=C[1]-A[1],ez=(C[2]-A[2])*scale;
          const nx=dy*ez-dz*ey,ny=dz*ex-dx*ez,nz=dx*ey-dy*ex;
          if(Math.abs(nz)<.005)continue;
          const angle=Math.abs((.25*nx-.45*ny+.85*nz)/Math.max(.0001,Math.hypot(nx,ny,nz)));
          const light=.53+.44*angle;
          tris.push([A,B,C,(A[2]+B[2]+C[2])/3,c,light]);
        }
      }
      tris.sort((a,b)=>a[3]-b[3]);
      for(const [A,B,C,d,c,light] of tris){
        ink.beginPath();ink.moveTo(A[0],A[1]);ink.lineTo(B[0],B[1]);ink.lineTo(C[0],C[1]);ink.closePath();
        ink.fillStyle="rgb("+c.map(x=>Math.round(x*light)).join(",")+")";ink.fill();
      }
      // Blend the finished anatomical projection once, not each triangle.
      ctx.save();ctx.globalAlpha=detail?.52:.35;
      ctx.drawImage(anatomy,0,0,w,h);ctx.restore();
    }
    const point=(p,r,fill)=>{
      const [x,y]=project(...p);
      ctx.beginPath();ctx.arc(x,y,r*scale,0,Math.PI*2);ctx.fillStyle=fill;ctx.fill();return [x,y];};
    const [rx,ry,rz]=eixosNucleo(data.cn_reference_mm3);
    for(const [i,p] of data.nuclei_mm.entries()){
      const [x,y]=project(...p);
      if(showRegions){
        const sx=scale*Math.hypot(rx*ca,ry*sa), sy=scale*Math.hypot(rx*sa*sb,ry*ca*sb,rz*cb);
        ctx.beginPath();ctx.ellipse(x,y,sx,sy,0,0,2*Math.PI);ctx.strokeStyle="#ffcb8155";ctx.lineWidth=.8;ctx.stroke();
      }
      const xyz=population[i], n=ustrVisiveis(scale), radius=Math.max(.65,USTR_RAIO_MM*scale);
      ctx.fillStyle="#f58dbb";ctx.beginPath();
      for(let j=0;j<3*n;j+=3){
        const [u,v]=project(xyz[j],xyz[j+1],xyz[j+2]);
        if(u<-radius||v<-radius||u>w+radius||v>h+radius)continue;
        if(radius<1.5){ctx.rect(u-radius/2,v-radius/2,radius,radius);continue;}
        for(let k=0;k<12;k++){
          const theta=k*Math.PI/6,r=k%2?radius*.32:radius;
          if(k===0)ctx.moveTo(u+r,v);else ctx.lineTo(u+r*Math.cos(theta),v+r*Math.sin(theta));
        }ctx.closePath();
      }ctx.fill();
      if(detail)label(i?"Núcleo coclear D*":"Núcleo coclear E*",x+(i?-4:4),y+(i?24:-12),"#ffcb81");
    }
    {
      for(const [i,p] of data.microphones_mm.entries()){
        const pinna=data.pavilions_mm[i];
        path([project(pinna[0],pinna[1]+3.8,pinna[2]),project(...p)],"#c8dbe4a0",1.2);
        const gain=lastFrame>=0&&wireLevels?(wireLevels[i*frames+lastFrame]||0)/255:0;
        const drawWire=(wire,alpha,w)=>path(wire.map(([x,y,z])=>project(x,-z,y)),`rgba(219,231,250,${alpha})`,w);
        const {hub,ctrl,mic,ends,controls}=cables[i];
        const q=(a,c,b,n)=>Array.from({length:n+1},(_,i)=>{
          const t=i/n,s=1-t;return a.map((x,j)=>s*s*x+2*s*t*c[j]+t*t*b[j]);
        });
        drawWire(q(mic,ctrl,hub,24),.49+.27*gain,Math.max(.8,.058*scale));
        for(const [j,end] of ends.entries())drawWire(q(hub,controls[j],end,12),.135+.145*gain,.58);
        ctx.beginPath();
        for(const [j,[x,y,z]] of outlines[i].entries()){
          const [u,v]=project(x,-z,y); if(j)ctx.lineTo(u,v);else ctx.moveTo(u,v);
        }
        ctx.closePath();ctx.fillStyle="#9882ba45";ctx.fill();

        point(p,.8,"#d6e4ee");
        // In projection, show shaded channel walls and their open terminal rims.
        const proj=([x,y,z])=>project(x,-z,y);
        for(const {points,band,ends} of bundles[i]){
          const axis=points.map(proj),diameter=2*outer*scale;
          path(axis,band<32?"#8d8cb7c0":"#a391c8c0",Math.max(.45,diameter));
          if(diameter>1.8)path(axis,"#4c456b",2*inner*scale);
          if(diameter>1.2)for(const {outside,inside} of ends){
            ctx.beginPath();
            for(const ring of [outside,inside]){
              ring.map(proj).forEach(([x,y],j)=>j?ctx.lineTo(x,y):ctx.moveTo(x,y));
              ctx.closePath();
            }
            ctx.fillStyle="#b5a9df";ctx.fill("evenodd");
          }
        }
        const xyz=cochleae[i],dot=Math.max(.58,.0045*scale);
        ctx.fillStyle="#a0a2b4";
        for(let j=0;j<xyz.length;j+=3){
          const [x,y]=project(xyz[j],-xyz[j+2],xyz[j+1]);
          const a=doses?.[i]?.[lastFrame*64+bands[j/3]]??0;
          if(doses)ctx.fillStyle=a?`rgb(${160-Math.round(107*a)},${162+Math.round(92*a)},${180-Math.round(63*a)})`:"#a0a2b4";
          ctx.fillRect(x-dot*.5,y-dot*.5,dot,dot);
        }
      }
    }
    const y=h*.69,x=w/2,r=scale*5;
    path([[x-r,y],[x+r,y]],"#dfeaf0");
    path([[x-r,y-3],[x-r,y+3]],"#dfeaf0");path([[x+r,y-3],[x+r,y+3]],"#dfeaf0");
    label("10 mm · 500 cubos",x,y+17);
    if(showRegions&&!detail){
      const keys=[["Frontal",colors.frontal],["Parietal",colors.parietal],["Temporal",colors.temporal],["Occipital",colors.occipital]];
      keys.forEach(([s,c],i)=>label(s,w*(i+1)/5,h*.75,"rgb("+c.join(",")+")"));
    }
  }
  const redraw=()=>{if(!frame)frame=requestAnimationFrame(draw);};
  new ResizeObserver(redraw).observe(palco);
  return {setData(value,reference){if(value.units!=="mm")throw Error("Unidade do atlas inválida");data=value;population=ustrIniciais(value);
    bands=reference.bands;
    cochleae=value.cochleae_mm.map((c,i)=>placeCochlea(reference,c,i));
    cables=value.microphones_mm.map(([x,y,z],i)=>entradaCoclear(cochleae[i],bands,[x,z,-y],i?1:-1));
    outlines=value.cochleae_mm.map(([,y,z],i)=>{
      const s=bordasEspiral(cochleae[i],z,-y).filter((_,i,a)=>i%4===0||i===a.length-1);
      return [...s.map(x=>x.inner),...s.map(x=>x.outer).reverse()];
    });
    const [rx]=eixosNucleo(value.cn_reference_mm3);
    bundles=value.cochleae_mm.map((c,i)=>feixeCoclear(reference,c,value.nuclei_mm[i],i,rx).map(g=>{
      const s=secoesCpro(g.points);
      return {...g,ends:[s[0],s.at(-1)].map(section=>({outside:anelCpro(section,outer),inside:anelCpro(section,inner)}))};
    }));
    mesh=value.meshes.map(m=>({id:m.id,vertices:decode(m.v,Int16Array),index:decode(m.index,Uint16Array)}));
    detail=false;zoom=1;this.show(true);},
    luzV18(green,f,CAN,NF){if(doses===green&&lastFrame===f)return;doses=f>=0?green:null;
      wireLevels=CAN;frames=NF;lastFrame=f;redraw();},
    show(on){enabled=on;canvas.hidden=!on;redraw();}, setRegions(on){showRegions=!!on;redraw();},
    focus(name){detail=name==="tronco";zoom=1;redraw();},
    zoomLevel(){const w=palco.clientWidth,h=palco.clientHeight;if(!w||!h)return null;
      return zoom*(detail?Math.min(w/94,h/59)/Math.min(w/139,h/136):1);},
    zoom(factor){zoom=Math.max(.65,Math.min(9,zoom/factor));redraw();}
  };
}
