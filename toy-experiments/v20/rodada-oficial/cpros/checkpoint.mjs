// Journals only accepted segments; commits the complete pending heap and
// counters atomically after syncing the segment file. Physics is unchanged.
import fs from 'node:fs';
const size=40,chunk=16384;
export class Checkpoint{
  constructor(base,fingerprint){
    this.json=base+'.estado.json'; this.raw=base+'.segmentos';
    this.fingerprint=fingerprint; this.count=0;this.state=null;
    if(fs.existsSync(this.json)){
      const obj=JSON.parse(fs.readFileSync(this.json));
      if(obj.schema!==1||obj.fingerprint!==fingerprint||!Number.isSafeInteger(obj.count)||obj.count<0)
        throw Error('Checkpoint de outra entrada ou versão');
      this.count=obj.count;this.state=obj.state;
      if(!fs.existsSync(this.raw)||fs.statSync(this.raw).size<this.count*size)
        throw Error('Journal menor que o checkpoint');
      fs.truncateSync(this.raw,this.count*size); // descartado só o sufixo sem commit
    }else if(fs.existsSync(this.raw))fs.truncateSync(this.raw,0);
  }
  restaurar(store,inserir){
    if(!this.count)return;
    const fd=fs.openSync(this.raw,'r'), bytes=Buffer.allocUnsafe(size*chunk);
    try{
      for(let i=0;i<this.count;){
        const n=Math.min(chunk,this.count-i);
        let l=0;while(l<size*n){const z=fs.readSync(fd,bytes,l,size*n-l,null);if(!z)throw Error('Journal truncado');l+=z;}
        for(let k=0;k<n;k++,i++){
          const j=k*size;
          const p=[bytes.readDoubleLE(j),bytes.readDoubleLE(j+8),bytes.readDoubleLE(j+16)];
          const t=bytes.readDoubleLE(j+24),id=bytes.readUInt32LE(j+32),prev=bytes.readUInt32LE(j+36);
          if(prev>i||!p.every(Number.isFinite)||!Number.isFinite(t)||(i&&t<store.time(i-1)))
            throw Error('Evento inválido no journal');
          store.add(p,t,id,prev);
          inserir(store.xyz(prev,[0,0,0]),p,i,id);
        }
      }
    }finally{fs.closeSync(fd);}
  }
  gravar(store,state){
    if(store.size<this.count)throw Error('Journal não pode voltar no tempo');
    const fd=fs.openSync(this.raw,'a');
    try{for(const b of store.events(this.count)){let n=0;while(n<b.length)n+=fs.writeSync(fd,b,n,b.length-n);}
      fs.fsyncSync(fd);
    }finally{fs.closeSync(fd);}
    const tmp=this.json+'.parcial',out=fs.openSync(tmp,'w');
    try{fs.writeFileSync(out,JSON.stringify({schema:1,fingerprint:this.fingerprint,count:store.size,state}));fs.fsyncSync(out);}
    finally{fs.closeSync(out);}
    fs.renameSync(tmp,this.json);
    this.count=store.size;
  }
}
