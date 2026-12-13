// Replay de apresentação, não substitui o UPRO bruto. UVIS v1 tem grupos
// (lado, faixa, ponto), com amostras reais simplificadas no mesmo relógio.
export function lerUprosVisuais(buffer, lado, parte) {
  const d = new DataView(buffer), out=[];
  if (d.byteLength<16 || d.getUint32(0)!==0x55564953 || d.getUint32(4,true)!==1 ||
      d.getUint32(8,true)!==lado.lado || d.getUint32(12,true)!==parte.upros ||
      lado.direcao!==1-2*lado.lado || lado.referencia_mm?.length!==3 ||
      !lado.referencia_mm.every(Number.isFinite))
    throw Error('Cabeçalho UVIS incompatível');
  const [x0,y0,z0]=lado.referencia_mm;
  let p=16, total=0, chaveAnterior=-1;
  for(let c=0;c<parte.upros;c++){
    if(p+12>d.byteLength) throw Error('Trajeto UVIS incompleto');
    const faixa=d.getUint16(p,true), ponto=d.getUint16(p+2,true), saiu=d.getUint32(p+4,true);
    const n=d.getUint32(p+8,true), chave=faixa*65536+ponto;
    p+=12;
    if(faixa<parte.faixa_inicial||faixa>=parte.faixa_inicial+8||ponto>=445||chave<=chaveAnterior||
       saiu>1||!n||n>(d.byteLength-p)/16||total+n>parte.amostras||(saiu&&n<2))
      throw Error('Identidade ou tamanho UVIS inválido');
    const xyz=new Float32Array(3*n), tempos=new Float32Array(n);
    let tAnt=-Infinity;
    for(let i=0;i<n;i++,p+=16){
      const x=d.getFloat32(p,true),y=d.getFloat32(p+4,true),z=d.getFloat32(p+8,true),t=d.getFloat32(p+12,true);
      if(![x,y,z,t].every(Number.isFinite)||t<0||t<=tAnt) throw Error('Amostra UVIS inválida');
      xyz[3*i]=x0+lado.direcao*x/1000;
      // UVIS references are already in Three world axes. Only local X is mirrored.
      xyz[3*i+1]=y0+y/1000;
      xyz[3*i+2]=z0+z/1000;
      tempos[i]=tAnt=t;
    }
    total+=n;chaveAnterior=chave;
    out.push({lado:lado.lado,faixa,ponto,saiu:Boolean(saiu),xyz,tempos});
  }
  if(p!==d.byteLength||total!==parte.amostras) throw Error('Tamanho UVIS divergente');
  return out;
}
