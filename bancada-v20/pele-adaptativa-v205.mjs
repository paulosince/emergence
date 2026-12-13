// V20.5: an envelope of occupied trajectories. No branch tree, lane quotas,
// synthetic trajectories or displacement of the recorded UVIS coordinates.
import {luzDaMembrana} from "./feixe-organico.js?v=v204";
const corners=[[0,0,0],[1,0,0],[1,1,0],[0,1,0],[0,0,1],[1,0,1],[1,1,1],[0,1,1]];
const tets=[[0,1,2,6],[0,2,3,6],[0,3,7,6],[0,7,4,6],[0,4,5,6],[0,5,1,6]];
const iso=.33, NEVER=1e9;

export function campoDosTrajetos(trilhas,limite=null){
  if(!trilhas.length)return null;
  const lo=[Infinity,Infinity,Infinity],hi=[-Infinity,-Infinity,-Infinity];
  for(const {xyz} of trilhas)for(let j=0;j<xyz.length;j++){
    const k=j%3,v=xyz[j];lo[k]=Math.min(lo[k],v);hi[k]=Math.max(hi[k],v);
  }
  // Resolution and smoothing are display scale only, never a diameter in the model.
  const transversal=Math.max(.50,hi[1]-lo[1],hi[2]-lo[2])/51;
  const passo=[Math.max(transversal,(hi[0]-lo[0])/112),transversal,transversal];
  const n=lo.map((v,k)=>Math.ceil((hi[k]-v)/passo[k])+9);
  const origem=lo.map((v,k)=>v-4*passo[k]);
  const [nx,ny,nz]=n,xy=nx*ny,N=xy*nz;
  const clock=new Float32Array(N).fill(NEVER),arrival=new Float32Array(N).fill(NEVER);
  const field=new Float32Array(N),seeds=[];
  function mark(x,y,z,t){
    const i=Math.round(x)+nx*Math.round(y)+xy*Math.round(z);
    if(clock[i]===NEVER)seeds.push(i);
    if(t<clock[i])clock[i]=t;
  }
  for(const {xyz,tempos} of trilhas){
    let x=0,y=0,z=0;
    for(let q=0;q<tempos.length;q++){
      const j=q*3,a=(xyz[j]-origem[0])/passo[0],b=(xyz[j+1]-origem[1])/passo[1],c=(xyz[j+2]-origem[2])/passo[2];
      const t=tempos[q],dt=q?t-tempos[q-1]:0;
      if(!q){mark(a,b,c,t);x=a;y=b;z=c;continue;}
      const count=Math.max(1,Math.ceil(Math.max(Math.abs(a-x),Math.abs(b-y),Math.abs(c-z))*1.6));
      for(let p=1;p<=count;p++){const u=p/count;mark(x+(a-x)*u,y+(b-y)*u,z+(c-z)*u,t-dt+dt*u);}
      x=a;y=b;z=c;
    }
  }
  const kernel=[];
  // Compact support: touching envelopes blend; empty space beyond support stays empty.
  for(let z=-3;z<=3;z++)for(let y=-3;y<=3;y++)for(let x=-2;x<=2;x++){
    const d=(x/2.2)**2+(y/2.8)**2+(z/2.8)**2;
    if(d<1)kernel.push([x+nx*y+xy*z,(1-d)**2]);
  }
  for(const seed of seeds)for(const [off,w] of kernel){
    const i=seed+off;
    field[i]=Math.max(field[i],w);
    if(w>=iso*.45)arrival[i]=Math.min(arrival[i],clock[seed]);
  }
  // Low-pass only along the route, allowing nearby sheets to separate where
  // the gap persists rather than tracing every single raster notch.
  const smooth=new Float32Array(N);
  for(let i=1;i<N-1;i++)smooth[i]=.20*field[i-1]+.60*field[i]+.20*field[i+1];
  for(let i=1;i<N-1;i++)if(smooth[i]>=iso*.32&&arrival[i]===NEVER)
    arrival[i]=Math.min(arrival[i-1],arrival[i+1]);
  if(limite){
    // The cochlea is an atlas landmark, not part of the bundled envelope.
    // Keep the spiral and emergence fan free; start the skin where the
    // atlas converges onto the Cpro, without moving any of the tracks.
    const rampa=Math.max(.8,2*passo[0]);
    for(let i=0;i<N;i++){
      const dist=(origem[0]+(i%nx)*passo[0]-limite.entrada)*limite.sinal;
      const u=Math.max(0,Math.min(1,dist/rampa));
      smooth[i]*=u*u*(3-2*u);
    }
  }
  return {n,origem,passo,field:smooth,arrival,iso};
}

export function contornoOcupado(g){
  if(!g)return null;
  const {n:[nx,ny,nz],passo:[dx,dy,dz],origem:[x0,y0,z0],field:f,arrival:a}=g,xy=nx*ny;
  const pos=[],normal=[],time=[];
  const offs=corners.map(([x,y,z])=>x+nx*y+xy*z);
  const grad=i=>[(f[i-1]-f[i+1])/dx,(f[i-nx]-f[i+nx])/dy,(f[i-xy]-f[i+xy])/dz];
  for(let z=1;z<nz-2;z++)for(let y=1;y<ny-2;y++)for(let x=1;x<nx-2;x++){
    const base=x+y*nx+z*xy;
    let inside=0;
    for(let j=0;j<8;j++)inside+=f[base+offs[j]]>=iso?1:0;
    if(!inside||inside===8)continue;
    const I=offs.map(i=>base+i);
    function edge(i,j){
      if(i>j)[i,j]=[j,i];
      const ia=I[i],ib=I[j],A=corners[i],B=corners[j],u=(iso-f[ia])/(f[ib]-f[ia]);
      const p=[x0+(x+A[0]+u*(B[0]-A[0]))*dx,y0+(y+A[1]+u*(B[1]-A[1]))*dy,z0+(z+A[2]+u*(B[2]-A[2]))*dz];
      const U=grad(ia),V=grad(ib),W=U.map((k,d)=>k+u*(V[d]-k));
      const length=Math.hypot(...W)||1;
      const ta=a[ia]===NEVER?a[ib]:a[ia],tb=a[ib]===NEVER?ta:a[ib];
      return [p,W.map(d=>d/length),ta+u*(tb-ta)];
    }
    function tri(A,B,C){
      const u=B[0].map((v,i)=>v-A[0][i]),v=C[0].map((v,i)=>v-A[0][i]);
      const cross=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];
      if(cross.reduce((s,v,i)=>s+v*(A[1][i]+B[1][i]+C[1][i]),0)<0)[B,C]=[C,B];
      for(const [p,n,t] of [A,B,C]){pos.push(...p);normal.push(...n);time.push(t);}
    }
    for(const t of tets){
      const yes=t.filter(i=>f[I[i]]>=iso),no=t.filter(i=>f[I[i]]<iso);
      if(yes.length===1)tri(...no.map(j=>edge(yes[0],j)));
      if(no.length===1)tri(...yes.map(i=>edge(i,no[0])));
      if(yes.length===2){
        const A=edge(yes[0],no[0]),B=edge(yes[0],no[1]),C=edge(yes[1],no[0]),D=edge(yes[1],no[1]);
        tri(A,B,C);tri(B,D,C);
      }
    }
  }
  return {pos:new Float32Array(pos),normal:new Float32Array(normal),time:new Float32Array(time)};
}

export function peleDosTrajetos(T,trilhas,tempo,limite){
  const m=contornoOcupado(campoDosTrajetos(trilhas,limite));
  if(!m?.pos.length)return null;
  const geo=new T.BufferGeometry();
  geo.setAttribute("position",new T.BufferAttribute(m.pos,3));
  geo.setAttribute("normal",new T.BufferAttribute(m.normal,3));
  geo.setAttribute("chegada",new T.BufferAttribute(m.time,1));
  const mat=new T.ShaderMaterial({uniforms:{tempo},side:T.DoubleSide,
    vertexShader:`attribute float chegada; varying float t; varying vec3 n,v;
      void main(){t=chegada;vec4 p=modelViewMatrix*vec4(position,1.);v=-p.xyz;n=normalMatrix*normal;gl_Position=projectionMatrix*p;}`,
    fragmentShader:`uniform float tempo; varying float t; varying vec3 n,v;
      ${luzDaMembrana}
      void main(){if(t>tempo)discard;vec4 c=membrana(n,v);
      gl_FragColor=vec4(c.rgb*(.80+.20*exp(-.018*length(v))),1.);}`});
  const o=new T.Mesh(geo,mat);o.name="V20.5: superfície dos trajetos ocupados";
  return o;
}
