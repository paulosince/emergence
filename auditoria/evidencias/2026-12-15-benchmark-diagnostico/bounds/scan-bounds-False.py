import pathlib,sys,time,statistics
import numpy as np
from numba import njit
source=pathlib.Path(sys.argv[1]).read_text()
# Extração literal do núcleo de soma da função histórica; apenas endereçamento
# do anel trocado pela linha do fixture. Sem regra B, disparo ou regulação.
start=source.index('            v = 0.0\n            nn = min(u_rn[u], RING)\n')
end=source.index('            if v >= LIMIAR',start)
block=source[start:end]
block=block.replace('min(u_rn[u], RING)','n').replace('u_ring_t[u - N, q3]','data[row,1+q3]').replace('u_ring_a[u - N, q3]','data[row,65+q3]')
namespace={'njit':njit,'J_RAPIDA':0.3e-3,'J_LENTA':0.9e-3}
exec('@njit(fastmath=False,boundscheck=False)\ndef scan(data,n,out):\n    for row in range(data.shape[0]):\n        t=data[row,0]\n'+ '\n'.join('        '+line[12:] for line in block.splitlines())+'\n        out[row]=v\n',namespace)
scan=namespace['scan']
root=pathlib.Path(sys.argv[2])
(root/'kernel-extraido.py').write_text(block)
data=np.fromfile(root/'ativas.bin',dtype='<f8').reshape(-1,129)
out=np.empty(len(data),dtype=np.float64)
start=time.perf_counter_ns();scan(data,64,out);print('numba_first_call_ns',time.perf_counter_ns()-start,file=sys.stderr)
sig=scan.signatures[0]
(root/'numba.ll').write_text(scan.inspect_llvm(sig))
(root/'numba.s').write_text(scan.inspect_asm(sig))
for profile in ['ativas','mistas','expiradas']:
 data=np.fromfile(root/(profile+'.bin'),dtype='<f8').reshape(-1,129)
 for n in [1,8,32,64]:
  scan(data,n,out);out.astype('<f8').tofile(root/(f'{profile}_{n}.numba.bin'))
  for _ in range(10):scan(data,n,out)
  reps=128
  for sample in range(11):
   start=time.perf_counter_ns()
   for _ in range(reps):scan(data,n,out)
   elapsed=time.perf_counter_ns()-start
   print(','.join(map(str,[profile,n,'numba',sample,reps,len(data),elapsed])))
