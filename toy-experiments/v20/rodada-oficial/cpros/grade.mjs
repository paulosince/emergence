// Índice espacial compacto: mesmas células, mesmos IDs na ordem de inserção.
// Evita o limite de 2^24 chaves do Map global e arrays JS por célula.
const SLAB=2**34, OFFSET=2**33+65536, DIV=2**32;
const SHIFT=18, CHUNK=1<<SHIFT, MASK=CHUNK-1;
function hash(k) {
  const a=k|0,b=(k/DIV)|0;
  let p=Math.imul(a^Math.imul(b,0x9e3779b9),0x85ebca6b);
  p=Math.imul(p^(p>>>13),0xc2b2ae35);
  return p^(p>>>16);
}
class Slab {
  n=0; keys=new Float64Array(64); tails=new Uint32Array(64);
  slot(k) {
    const a=this.keys,mask=a.length-1;
    let i=hash(k)&mask;
    while(a[i]!==0&&a[i]!==k)i=(i+1)&mask;
    return i;
  }
  grow() {
    const keys=this.keys,tails=this.tails;
    this.keys=new Float64Array(keys.length*2);
    this.tails=new Uint32Array(tails.length*2);
    for(let i=0;i<keys.length;i++)if(keys[i]) {
      const p=this.slot(keys[i]);this.keys[p]=keys[i];this.tails[p]=tails[i];
    }
  }
}
export class Grade {
  #slabs=new Map(); #links=[]; #count=0;
  #next(id) {return this.#links[id>>>SHIFT][2*(id&MASK)];}
  #set(id,next) {this.#links[id>>>SHIFT][2*(id&MASK)]=next;}
  adicionar(key,segment) {
    const g=key+OFFSET,x=Math.floor(g/SLAB),k=g-x*SLAB+1;
    let slab=this.#slabs.get(x);
    if(!slab){slab=new Slab();this.#slabs.set(x,slab);}
    let i=slab.slot(k);
    if(!slab.keys[i]){
      if((slab.n+1)*4>slab.keys.length*3){slab.grow();i=slab.slot(k);}
      slab.keys[i]=k;slab.n++;
    }
    const id=++this.#count;
    if(id>0xffffffff)throw RangeError('Associações da grade excederam uint32');
    const n=id>>>SHIFT, off=id&MASK;
    if(!this.#links[n])this.#links[n]=new Uint32Array(2*CHUNK);
    const tail=slab.tails[i];
    this.#links[n][2*off]=tail?this.#next(tail):id;
    this.#links[n][2*off+1]=segment;
    if(tail)this.#set(tail,id);
    slab.tails[i]=id;
  }
  coletar(key,destino) {
    const g=key+OFFSET,x=Math.floor(g/SLAB),slab=this.#slabs.get(x);
    if(!slab)return;
    const tail=slab.tails[slab.slot(g-x*SLAB+1)];
    if(!tail)return;
    let id=this.#next(tail);
    while(true){
      destino.add(this.#links[id>>>SHIFT][2*(id&MASK)+1]);
      if(id===tail)break;
      id=this.#next(id);
    }
  }
}
