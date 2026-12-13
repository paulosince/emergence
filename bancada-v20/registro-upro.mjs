// Decodifica trilhas da PCRT em ordem, sem inventar posição ou conexão.
// Não calcula caminhos, crescimento, velocidade de simulação ou aceites.
const HEADER=16, EVENT=40;
const finite=Number.isFinite;

export async function* pontosUpro(stream, metrics) {
  const q=metrics?.reference_mm, dir=metrics?.ear_x_direction;
  if(!Array.isArray(q)||q.length!==3||!q.every(finite)||
     (dir!==1&&dir!==-1)||dir!==1-2*metrics.ear||
     !Number.isSafeInteger(metrics.pontos_registrados)||metrics.pontos_registrados<0)
    throw Error('Metadados UPRO inválidos');
  const reader=stream.getReader();
  let resto=new Uint8Array(), max=null, idx=0, anterior=-Infinity, fim=false;
  try {
    while(true){
      const {value,done}=await reader.read();
      if(done){fim=true;break;}
      const bytes=new Uint8Array(resto.length+value.length);
      bytes.set(resto);bytes.set(value,resto.length);
      const d=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
      let offset=0;
      if(max===null){
        if(bytes.length<HEADER){resto=bytes;continue;}
        if(d.getUint32(0,false)!==0x5550524f||d.getUint32(4,true)!==1)
          throw Error('Formato UPRO desconhecido');
        const n=d.getBigUint64(8,true);
        if(n!==BigInt(metrics.pontos_registrados)||n>0xffffffffn)
          throw Error('Total UPRO divergente');
        max=Number(n);offset=HEADER;
      }
      const quantidade=Math.floor((bytes.length-offset)/EVENT);
      if(idx+quantidade>max)throw Error('Registro UPRO excedente');
      if(quantidade){
        const xyz=new Float64Array(3*quantidade), tempo_s=new Float64Array(quantidade),
          origem=new Uint32Array(quantidade), predecessor=new Uint32Array(quantidade);
        for(let j=0;j<quantidade;j++,offset+=EVENT){
          const x=d.getFloat64(offset,true), y=d.getFloat64(offset+8,true),
            z=d.getFloat64(offset+16,true), t=d.getFloat64(offset+24,true),
            ant=d.getUint32(offset+36,true);
          if(!finite(t)||!finite(x)||!finite(y)||!finite(z)||t<anterior||ant>idx+j)
            throw Error('Ponto UPRO inválido');
          anterior=t;
          // Coordenada de renderização do atlas oficial: (X, Z, -Y).
          xyz[3*j]=q[0]+dir*x/1000;
          xyz[3*j+1]=q[2]+z/1000;
          xyz[3*j+2]=-(q[1]+y/1000);
          tempo_s[j]=t;
          origem[j]=d.getUint32(offset+32,true);
          predecessor[j]=ant;
        }
        yield {idx,xyz,tempo_s,origem,predecessor};
        idx+=quantidade;
      }
      resto=bytes.slice(offset);
    }
    if(max===null||idx!==max||resto.length)throw Error('Registro UPRO incompleto ou excedente');
  } finally {
    if(!fim)await reader.cancel().catch(()=>{});
    reader.releaseLock();
  }
}

export async function abrirRegistroUpro(url, metrics, {signal}={}) {
  const r=await fetch(url,{signal});
  if(!r.ok||!r.body)throw Error('Não foi possível abrir o registro UPRO');
  // O atlas serve o arquivo gzip como dado, sem Content-Encoding: gzip.
  // Chrome/Safari podem entregar bytes já descomprimidos se um CDN anuncia
  // Content-Encoding; detectar a assinatura real evita descompressão dupla.
  const reader=r.body.getReader();
  const head=[];
  let n=0;
  try {
    while(n<2){
      const {value,done}=await reader.read();
      if(done)throw Error('Sem dados no registro UPRO');
      if(value.length){head.push(value);n+=value.length;}
    }
  } catch(e){
    await reader.cancel().catch(()=>{});
    reader.releaseLock();
    throw e;
  }
  const gzip=head[0][0]===31&&(head[0].length===1?head[1][0]:head[0][1])===139;
  const fonte=new ReadableStream({
    async pull(c){
      if(head.length){c.enqueue(head.shift());return;}
      try{
        const {value,done}=await reader.read();
        if(done){reader.releaseLock();c.close();}
        else c.enqueue(value);
      }catch(e){reader.releaseLock();c.error(e);}
    },
    async cancel(reason){try{await reader.cancel(reason);}finally{reader.releaseLock();}}
  });
  return pontosUpro(gzip?fonte.pipeThrough(new DecompressionStream('gzip')):fonte,metrics);
}
