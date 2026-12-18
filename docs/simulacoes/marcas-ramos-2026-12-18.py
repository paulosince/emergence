# Simulação de marcas por ramo: janela Hebbiana x vida útil. Inteiros, tick = 1 ns.
MS=1_000_000; S=1000*MS; MIN=60*S
U64=2**64-1
def padroes():
    p={}
    p['1 disparo']=[0]
    p['rajada 5x a cada 20 ms']=[i*20*MS for i in range(5)]
    p['rajada 10x a cada 30 ms']=[i*30*MS for i in range(10)]
    p['3 episódios, 1 s de intervalo']=[i*S for i in range(3)]
    p['tônico 5 Hz por 60 s']=[i*200*MS for i in range(300)]
    p['tônico 20 Hz por 60 s']=[i*50*MS for i in range(1200)]
    return p
def sim(ev,W,L,regra):
    ramos=[]  # [inicio_janela(tick), vida_restante_no_fim(ts expiracao), n]
    for t in ev:
        # ramo com janela aberta: âncora = 1a marca; encadeado = última marca
        alvo=None
        for r in ramos:
            ref = r['t0'] if regra=='ancora' else r['tult']
            if t-ref < W and r['exp']>t: alvo=r
        if alvo:
            rest=alvo['exp']-t
            alvo['exp']=t+rest+L   # soma de vidas úteis
            alvo['tult']=t; alvo['n']+=1
        else:
            ramos.append({'t0':t,'tult':t,'exp':t+L,'n':1})
    # simultâneos máx
    pts=[]
    for r in ramos: pts+= [(r['t0'],1),(r['exp'],-1)]
    pts.sort(key=lambda x:(x[0],x[1])); c=m=0
    for _,d in pts: c+=d; m=max(m,c)
    vida=max(r['exp']-r['t0'] for r in ramos)
    return len(ramos),m,vida,max(r['exp'] for r in ramos)
def fmt(t):
    s=t/S
    if s<120: return f'{s:.1f} s'
    if s<7200: return f'{s/60:.1f} min'
    return f'{s/3600:.1f} h'
for nome,ev in padroes().items():
    print('\n##',nome)
    print('W | L | regra | ramos | simult. máx | vida máx de um ramo | última expira em')
    for W in (50*MS,100*MS,200*MS):
        for L in (5*MIN,19*MIN,60*MIN):
            for regra in ('ancora','encadeado'):
                n,m,v,e=sim(ev,W,L,regra)
                print(f'{W//MS} ms | {L//MIN} min | {regra} | {n} | {m} | {fmt(v)} | {fmt(e)}')
print('\nL em ticks:',{k:v for k,v in [('5min',5*MIN),('19min',19*MIN),('60min',60*MIN)]})
for L in (5*MIN,19*MIN,60*MIN):
    k=U64//L
    print(f'L={L//MIN} min: u64 estoura após {k} somas; a 20 Hz encadeado = {k/20/86400:.1f} dias de disparo contínuo')
