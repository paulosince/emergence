"""Simulação ilustrativa (18/12/2026): queda da estabilidade sem disparo, constantes de Abraham 2002 (S-32).
No meio da faixa estável usa uma RETA de 1 a 32 dias, que NÃO está decidida. Confiança fixa em cada caso.
Poda quando a estabilidade fica abaixo de 1 milionésimo (zero na escala inteira, S-29)."""
import math
E,K=0.1,0.64
def tau(C):
    if C<E: return 0.7
    if C>=K: return 127.0
    return 1+31*(C-E)/(K-E)          # reta: calibração NÃO decidida
def run(c,s,dt=0.001):
    t=0; marcas={}; cls=None
    while s>=1e-6:
        C=c*s; k='E' if C<E else ('C' if C>=K else 'S')
        if k!=cls: marcas[k]=round(t,1); cls=k
        s*=math.exp(-dt/tau(C)); t+=dt
    return marcas, round(t,1)
for c,s in [(0.5,0.1),(0.8,0.5),(0.9,0.95),(1.0,1.0)]:
    print(c,s,run(c,s))
