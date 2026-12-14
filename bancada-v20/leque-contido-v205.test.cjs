const {test}=require("node:test"),assert=require("node:assert/strict");
const {readFileSync}=require("node:fs"),from=path=>readFileSync(__dirname+"/"+path);
const T=require("three");
test("V20.5 reduz leque e bulbo, sem mover o eixo ou a cóclea",async()=>{
 const [coch,nerve,ustr,original,ajuste]=await Promise.all([
  import("./geometria-coclear.js"),import("./feixe-organico.js"),import("./ustr-iniciais.js"),
  import("./pele-continua-cpro.js"),import("./pele-continua-contida-v205.js")
 ]);
 const b=from("v19-origens.bin"),ref=coch.parseCochlearReference(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));
 const atlas=JSON.parse(from("mapa-sdom.json")),[ra]=ustr.eixosNucleo(atlas.cn_reference_mm3);
 for(let lado=0;lado<2;lado++){
  const f=nerve.envelopeCpro(ref,atlas.cochleae_mm[lado],atlas.nuclei_mm[lado],lado,ra),end=f.perfil.at(-1);
  const paths=Array.from({length:4},(_,i)=>{const a=i*Math.PI/2, y=end.y+Math.cos(a),z=end.z+Math.sin(a);return {points:[[0,f.entrada,y,z],[1,f.boca,y,z]]};});
  function build(mod){
   const g=new T.Group(),m=new T.Mesh(new T.BufferGeometry(),new T.MeshBasicMaterial());g.add(m);
   return mod.instalarPeleContinua(T,{...f,malha:m},()=>({material:{dispose(){}}}),paths,undefined,true);
  }
  const orig=build(original),nova=build(ajuste),A=orig.portas(paths),B=nova.portas(paths);
  assert.equal(nova.f.boca,orig.f.boca);assert.equal(nova.f.entrada,orig.f.entrada);
  assert.equal(nova.f.bulbo,orig.f.bulbo);assert.equal(nova.f.perfil[0].r,orig.f.perfil[0].r);
  const oldBulbo=orig.f.perfil.at(-1).r,newBulbo=nova.f.perfil.at(-1).r;
  assert(newBulbo<oldBulbo*.87&&newBulbo>oldBulbo*.75);
  assert(B.every((p,i)=>p.raioSubfeixe<A[i].raioSubfeixe*.9));
  const sinal=f.sinal;
  const distancia=(pp,x)=>pp.flatMap((a,i)=>pp.slice(i+1).map(b=>{
   const p=a.eixo(x),q=b.eixo(x);return Math.hypot(p[1]-q[1],p[2]-q[2]);
  }));
  const xs=Array.from({length:25},(_,i)=>f.boca-i*sinal*.45);
  const pico=ps=>Math.max(...xs.flatMap(x=>distancia(ps,x)));
  assert(pico(B)<pico(A)*.78 && pico(B)>pico(A)*.45);
  const x=f.bulbo*.38+f.boca*.62;
  assert(Math.min(...distancia(B,x))>2*B[0].raioSubfeixe,"os subfeixes não devem se atravessar");
  console.log(JSON.stringify({lado,bulbo_mm:[2*oldBulbo,2*newBulbo],abertura_pico_mm:[pico(A),pico(B)],raio_subfeixes_mm:[A[0].raioSubfeixe,B[0].raioSubfeixe]}));
  orig.soltar();nova.soltar();
 }
});