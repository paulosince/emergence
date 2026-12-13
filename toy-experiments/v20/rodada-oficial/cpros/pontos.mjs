// Store one endpoint per growth event. Segment start is its prior event,
// or the same point for a birth. All coordinates and timestamps are Float64.
const CHUNK=1<<16, MASK=CHUNK-1;
export class Pontos {
  #blocks=[];
  size=0;
  add(p,t,owner,prev){
    const idx=this.size++;
    if(idx>=0xffffffff)throw RangeError('Índice de trajetória excedeu uint32');
    const off=idx&MASK;
    if(!off)this.#blocks.push({v:new Float64Array(4*CHUNK),u:new Uint32Array(2*CHUNK)});
    const b=this.#blocks[idx>>>16];
    b.v.set([p[0],p[1],p[2],t],off*4);
    b.u.set([owner,prev<0?idx:prev],off*2);
    return idx;
  }
  xyz(i,out){
    const v=this.#blocks[i>>>16].v,at=(i&MASK)*4;
    out[0]=v[at];out[1]=v[at+1];out[2]=v[at+2];
    return out;
  }
  time(i){return this.#blocks[i>>>16].v[(i&MASK)*4+3];}
  owner(i){return this.#blocks[i>>>16].u[(i&MASK)*2];}
  prev(i){return this.#blocks[i>>>16].u[(i&MASK)*2+1];}
  *binary(){
    const h=Buffer.alloc(16);
    h.write('UPRO',0);h.writeUInt32LE(1,4);h.writeBigUInt64LE(BigInt(this.size),8);
    yield h;
    yield* this.events();
  }
  *events(from=0){
    if(!Number.isInteger(from)||from<0||from>this.size)throw RangeError('Ponto inicial inválido');
    for(let i=from>>>16;i<this.#blocks.length;i++){
      const first=i===(from>>>16)?from&MASK:0;
      const n=Math.min(CHUNK,this.size-i*CHUNK)-first,b=this.#blocks[i];
      // Explicit little endian encoding to keep the replay portable.
      const bytes=Buffer.allocUnsafe(n*40);
      for(let j=0;j<n;j++){
        for(let k=0;k<4;k++)bytes.writeDoubleLE(b.v[4*(first+j)+k],40*j+8*k);
        for(let k=0;k<2;k++)bytes.writeUInt32LE(b.u[2*(first+j)+k],40*j+32+4*k);
      }
      yield bytes;
    }
  }
}
