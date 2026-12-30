#!/usr/bin/env python3
"""S149 oráculo independente: centros inteiros dos 64^3 elementos da
carta cúbica inscrita no elipsoide. Cada testemunha é posição de
consulta, não soma, Uint, Ustr, caminho nem estímulo selecionado."""
import pathlib,math,struct,sys,json,hashlib
root=pathlib.Path(__file__).resolve().parents[3]
h=root/"oficial-rust/ensaios/transducao-v18-rust/hardware"
d=pathlib.Path(sys.argv[1]);d.mkdir(parents=True,exist_ok=True)
m=json.loads((h/"ril-campo.json").read_text());a,b,c=json.loads((h/"geometria-ril-manifesto.json").read_text())["nucleos"]["semieixos_pm"]
assert m["sha256_binario"]==hashlib.sha256((h/"ril-campo.bin").read_bytes()).hexdigest()
def nearest_sqrt_signed(num,den):
    sign=-1 if num<0 else 1
    n=num*num
    k=math.isqrt(n//den)
    midpoint=(2*k+1)**2*den
    v=k+(4*n>midpoint or (4*n==midpoint and k%2))
    return sign*v
# Transformação inversa analítica do sistema ortogonal normalizado,
# carta [-1/sqrt3,+1/sqrt3]^3. Coordenada a meio da célula.
xs=[nearest_sqrt_signed(a*(2*i-63),64**2*3) for i in range(64)]
ys={delta:nearest_sqrt_signed(b*2*delta,64**2*6) for delta in range(-63,64)}
zs={s:nearest_sqrt_signed(c*(2*s-126),64**2*6) for s in range(127)}
with (d/"centros-inscritos.bin").open("wb") as f:
    for r in range(64):
        for i in range(64):
            for l in range(64):
                f.write(struct.pack("<qqq",xs[i],ys[l-r],zs[r+l]))
print("S149 vértices/centros",64**3,"combinações; modos",m["envolvente_com_volume"],m["inscrita_com_volume"])
