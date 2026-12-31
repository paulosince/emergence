//! S313: guarda de material de peças em poses analíticas, sem
//! escolher um centro físico arredondado. Material novo contra
//! matéria COMPLETA histórica; só junção comprovada é exceção.
use crate::{Instante,Voxel,espaco::influencia::Caixa,adam::transducao::transdutor_candidato::UtrdAuditiva};
use super::{upro_arco_universo::{ArcoUniverso,PrefixoCurvo},upro_reta_pose::{RetaUniverso,PrefixoReta},
    upro_arco_certificado::{MateriaArco,MaterialAngularCert},upro_pose_curva::{TrajetoAnalitico,PassoPose,TrajetoFracionario,PassoAngular,QuadroCurvo,PosicaoCertificada},
    upro_guarda_curva::GuardaCurva,upro_geometria::TrechoUpro,
    malha_snapshot_indice::FonteMaterialUstr,ustr_ocupacao::{caixa_fora_soma,caixa_fora_frusto,OcupacaoCandidata},
    ustr_morfologia::Extremidade,ustr_material_rede::USTR_FRONTEIRA_INICIAL};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroPeca{Geometria,Tempo,Capacidade,Material}
#[derive(Clone,Debug)]
pub enum PecaUniverso{Arco(ArcoUniverso),Reta(RetaUniverso)}
impl PecaUniverso{
    pub fn nova(id:u64,upro:u64,ramo:u64,epoca:Instante,prefixo:TrajetoAnalitico,passo:PassoPose)->Result<Self,ErroPeca>{
        if passo.k0==passo.k1{Ok(Self::Reta(RetaUniverso::novo(id,upro,ramo,epoca,prefixo,passo).map_err(|_|ErroPeca::Geometria)?))}
        else{Ok(Self::Arco(ArcoUniverso::novo(id,upro,ramo,epoca,prefixo,passo).map_err(|_|ErroPeca::Geometria)?))}
    }
    pub fn identidade(&self)->(u64,u64,u64,Instante){match self{Self::Arco(a)=>(a.id,a.upro,a.ramo,a.epoca()),Self::Reta(a)=>(a.id,a.upro,a.ramo,a.epoca())}}
    pub fn inicio(&self)->Result<Instante,ErroPeca>{match self{Self::Arco(a)=>a.inicio().map_err(|_|ErroPeca::Tempo),Self::Reta(a)=>a.inicio().map_err(|_|ErroPeca::Tempo)}}
    pub fn fim(&self)->Result<Instante,ErroPeca>{match self{Self::Arco(a)=>a.fim().map_err(|_|ErroPeca::Tempo),Self::Reta(a)=>a.fim().map_err(|_|ErroPeca::Tempo)}}
    pub fn prefixo(&self)->&TrajetoAnalitico{match self{Self::Arco(a)=>a.prefixo(),Self::Reta(a)=>a.prefixo()}}
    pub fn trajeto_ao_fim(&self)->Result<TrajetoAnalitico,ErroPeca>{match self{Self::Arco(a)=>a.trajeto_ao_fim().map_err(|_|ErroPeca::Geometria),Self::Reta(a)=>a.trajeto_ao_fim().map_err(|_|ErroPeca::Geometria)}}
    pub fn certificar(&self,t:Instante,bits:u32)->Result<Option<PrefixoPeca>,ErroPeca>{
        match self{Self::Arco(a)=>Ok(a.certificar_prefixo(t,bits).map_err(|_|ErroPeca::Geometria)?.map(PrefixoPeca::Arco)),
            Self::Reta(a)=>Ok(a.certificar_prefixo(t,bits).map_err(|_|ErroPeca::Geometria)?.map(PrefixoPeca::Reta))}
    }
    /// S315. Separação física em um plano normal à tangente
    /// da junção ao fim de self. Se n·T=a>0 e rκ<1, os dois
    /// extremos n·c±r√(1-a²) da projeção de cada disco são
    /// estritamente crescentes: |d(radial)/ds|≤rκa<a.
    /// Consequência: self atrás do plano, nova matéria de b à
    /// frente. A prova usa todas as peças entre ambos, não dono
    /// ou proximidade de índices. Quadros diferentes ficam para
    /// a guarda geral; a condição suficiente NÃO é teste de colisão.
    pub fn separacao_por_plano(&self,b:&Self,bits:u32)->Result<bool,ErroPeca>{
        use super::upro_arco_certificado::{certificar_arco,ValidadeRaio};
        use rug::Rational;
        let (i,u,r,e)=self.identidade();let (j,v,s,f)=b.identidade();
        if i==j||u!=v||r!=s||e!=f||self.fim()?>b.inicio()?{return Ok(false);}
        let fim=self.trajeto_ao_fim()?;if !fim.prefixo_exato_de(b.prefixo()){return Ok(false);}
        let traj=b.trajeto_ao_fim()?;
        let Some(ultimo)=fim.passos().last()else{return Ok(false);};
        let n=ultimo.quadro.tangente(traj.escala(),ultimo.k1).map_err(|_|ErroPeca::Geometria)?;
        let start=self.prefixo().passos().len();
        if start>=traj.passos().len(){return Ok(false);}
        for p in &traj.passos()[start..]{
            // Todos os ângulos interiores ficam entre os extremos
            // no mesmo setor [0, π/2], logo mínimo de n·T ocorre
            // num extremo. Não inferir de k se quadro muda.
            // Reta tem tangente constante, ainda que o quadro lateral
            // seja diferente; para arco mantemos a prova conservadora.
            if p.k0!=p.k1&&p.quadro!=ultimo.quadro{return Ok(false);}
            for k in [p.k0,p.k1]{
                let t=p.quadro.tangente(traj.escala(),k).map_err(|_|ErroPeca::Geometria)?;
                let a=(0..3).fold(Rational::from(0),|z,h|z+Rational::from(&n[h]*&t[h]));
                if a<=0{return Ok(false);}
            }
            if p.k0!=p.k1&&certificar_arco(traj.escala(),p.k0,p.k1,traj.espessura(),bits).map_err(|_|ErroPeca::Geometria)?.raiz!=ValidadeRaio::Livre{return Ok(false);}
        }
        Ok(true)
    }
    pub fn precede_por_juncao(&self,b:&Self)->Result<bool,ErroPeca>{
        let (i,u,r,e)=self.identidade();let (j,v,s,f)=b.identidade();
        Ok(i!=j&&u==v&&r==s&&e==f&&self.fim()?==b.inicio()?&&self.trajeto_ao_fim()?==*b.prefixo())
    }
}
/// S341: testemunho de peça encerrada antecipadamente. Conserva
/// a expressão original e seu último quantum permitido; todas as
/// consultas históricas anteriores seguem a peça original e as
/// posteriores consultam o mesmo prefixo sem matéria futura.
/// Ainda não é transação do Motor nem autorização de novo avanço.
#[derive(Clone,Debug)]
pub struct PecaInterrompida{original:PecaUniverso,ate:Instante,pose:super::upro_pose_curva::PoseParcial}
impl PecaInterrompida{
    pub fn nova(original:PecaUniverso,ate:Instante)->Result<Self,ErroPeca>{
        let inicio=original.inicio()?;if ate<inicio||ate>=original.fim()?{return Err(ErroPeca::Tempo);}
        let full=original.trajeto_ao_fim()?;
        let passo=full.passos().last().ok_or(ErroPeca::Geometria)?.clone();
        let pose=super::upro_pose_curva::PoseParcial::nova(original.prefixo().clone(),passo,ate.femtossegundos()-inicio.femtossegundos()).map_err(|_|ErroPeca::Geometria)?;
        Ok(Self{original,ate,pose})
    }
    pub fn identidade(&self)->(u64,u64,u64,Instante){self.original.identidade()}
    pub fn inicio(&self)->Result<Instante,ErroPeca>{self.original.inicio()}
    pub fn fim(&self)->Instante{self.ate}
    pub fn pose(&self)->&super::upro_pose_curva::PoseParcial{&self.pose}
    pub fn certificar(&self,t:Instante,bits:u32)->Result<Option<PrefixoPeca>,ErroPeca>{self.original.certificar(t.min(self.ate),bits)}
}
/// S344: peça temporal de comprimento fracionário. Clipping
/// não muda a expressão do arco que efetivamente cresceu. O
/// histórico retém duração planejada e o limite realizado.
#[derive(Clone,Debug)]
pub struct PecaFracionaria{id:u64,upro:u64,ramo:u64,epoca:Instante,prefixo:TrajetoFracionario,passo:PassoAngular,limite_fs:u128}
impl PecaFracionaria{
    pub fn nova(id:u64,upro:u64,ramo:u64,epoca:Instante,prefixo:TrajetoFracionario,passo:PassoAngular)->Result<Self,ErroPeca>{
        let mut t=prefixo.clone();t.adicionar(passo.clone()).map_err(|_|ErroPeca::Geometria)?;
        let limite_fs=passo.fs;Ok(Self{id,upro,ramo,epoca,prefixo,passo,limite_fs})
    }
    /// Conversão simbólica, sem arredondar centro, comprimento ou tangente.
    /// Mantemos a expressão legada no histórico; esta conversão serve
    /// à continuidade e prova de separação do novo corpo.
    pub fn de_inteira(a:&PecaUniverso)->Result<Self,ErroPeca>{
        use super::upro_arco_certificado::AnguloAnalitico;
        let (id,u,r,e)=a.identidade();
        let full=a.trajeto_ao_fim()?;let p=full.passos().last().ok_or(ErroPeca::Geometria)?;
        let pre=TrajetoFracionario::de_inteiro(a.prefixo()).map_err(|_|ErroPeca::Geometria)?;
        let fs=a.fim()?.femtossegundos().checked_sub(a.inicio()?.femtossegundos()).ok_or(ErroPeca::Tempo)?;
        let x=Self::nova(id,u,r,e,pre,PassoAngular{quadro:p.quadro.clone(),inicio:AnguloAnalitico::grade(p.k0),fim:AnguloAnalitico::grade(p.k1),fs})?;
        if x.inicio()?!=a.inicio()?||x.fim()?!=a.fim()?{return Err(ErroPeca::Tempo);}
        Ok(x)
    }
    pub fn identidade(&self)->(u64,u64,u64,Instante){(self.id,self.upro,self.ramo,self.epoca)}
    pub fn prefixo(&self)->&TrajetoFracionario{&self.prefixo}
    pub fn inicio(&self)->Result<Instante,ErroPeca>{self.epoca.somar(crate::Duracao::de_femtossegundos(self.prefixo.crescimento_fs())).ok_or(ErroPeca::Tempo)}
    pub fn fim(&self)->Result<Instante,ErroPeca>{self.inicio()?.somar(crate::Duracao::de_femtossegundos(self.limite_fs)).ok_or(ErroPeca::Tempo)}
    pub fn interromper(&self,t:Instante)->Result<Self,ErroPeca>{
        let i=self.inicio()?;if t<i||t>self.fim()?{return Err(ErroPeca::Tempo);}
        let mut a=self.clone();a.limite_fs=t.femtossegundos()-i.femtossegundos();Ok(a)
    }
    fn passo_realizado(&self)->Result<PassoAngular,ErroPeca>{
        let mut p=self.passo.clone();p.fim=p.inicio.interpolar(&p.fim,self.limite_fs,p.fs).map_err(|_|ErroPeca::Geometria)?;p.fs=self.limite_fs;Ok(p)
    }
    pub fn trajeto_ao_fim(&self)->Result<TrajetoFracionario,ErroPeca>{
        let mut t=self.prefixo.clone();
        if self.limite_fs!=0{t.adicionar(self.passo_realizado()?).map_err(|_|ErroPeca::Geometria)?;}Ok(t)
    }
    pub fn certificar(&self,t:Instante,bits:u32)->Result<Option<PrefixoPeca>,ErroPeca>{
        let i=self.inicio()?;if t<i{return Ok(None);}
        let elapsed=(t.femtossegundos()-i.femtossegundos()).min(self.limite_fs);
        let p=&self.passo;let pos=self.prefixo.certificar(bits).map_err(|_|ErroPeca::Geometria)?;
        let a=MaterialAngularCert::novo(self.prefixo.escala(),&p.inicio,&p.fim,self.prefixo.espessura(),elapsed,p.fs,bits).map_err(|_|ErroPeca::Geometria)?;
        let(l,h)=a.envolvente_continua(self.prefixo.espessura(),false).map_err(|_|ErroPeca::Geometria)?;
        let(lo,hi)=pos.caixa_mundo(&p.quadro,l,h).map_err(|_|ErroPeca::Geometria)?;
        Ok(Some(PrefixoPeca::Fracionaria(PrefixoFracionario{a,pos,quadro:p.quadro.clone(),lo,hi})))
    }
    /// Mesma prova S315, agora com ângulos simbólicos. A projeção
    /// de extremos da seção cresce para n·T>0 e R>r. Se qualquer
    /// quadro divergir ou positividade/raio não for provado, NÃO
    /// excluir colisão por identidade de Upro.
    pub fn separacao_por_plano(&self,b:&Self,bits:u32)->Result<bool,ErroPeca>{
        if self.id==b.id||self.upro!=b.upro||self.ramo!=b.ramo||self.epoca!=b.epoca||self.fim()?>b.inicio()?||self.limite_fs==0{return Ok(false);}
        let corte=self.trajeto_ao_fim()?;if !corte.prefixo_exato_de(&b.prefixo){return Ok(false);}
        let fim=b.trajeto_ao_fim()?;
        let n=corte.passos().last().ok_or(ErroPeca::Geometria)?;
        for p in &fim.passos()[self.prefixo.passos().len()..]{
            if p.quadro!=n.quadro{
                // S349: se a normal da junção é exatamente a
                // preferência axial, trocar só a direção lateral
                // conserva n·T=cos(theta) em qualquer novo quadro
                // de mesma tangente longitudinal. Não estender
                // essa prova a uma normal oblíqua/fracionária.
                if n.fim.grau_exato()!=Some(0)||n.quadro.tangente(fim.escala(),0).map_err(|_|ErroPeca::Geometria)?!=p.quadro.tangente(fim.escala(),0).map_err(|_|ErroPeca::Geometria)?{return Ok(false);}
            }
            for a in [&p.inicio,&p.fim]{
                if !n.fim.produto_positivo(a,fim.escala(),bits).map_err(|_|ErroPeca::Geometria)?{return Ok(false);}
            }
            if MaterialAngularCert::novo(fim.escala(),&p.inicio,&p.fim,fim.espessura(),p.fs,p.fs,bits).is_err(){return Ok(false);}
        }
        Ok(true)
    }
}
pub struct PrefixoFracionario{a:MaterialAngularCert,pos:PosicaoCertificada,quadro:QuadroCurvo,lo:Voxel,hi:Voxel}
impl PrefixoFracionario{
    pub fn limites(&self)->(Voxel,Voxel){(self.lo,self.hi)}
    pub(super) fn limite_terminal(&self)->Result<super::upro_pose_curva::LimiteDiscoAnalitico,ErroPeca>{
        self.pos.limite_disco(&self.quadro,self.a.pose_local(),self.a.raio2_terminal().map_err(|_|ErroPeca::Capacidade)?).map_err(|_|ErroPeca::Geometria)
    }
    pub fn caixa(&self,l:Voxel,h:Voxel,novo:bool)->Result<MateriaArco,ErroPeca>{
        let(lo,hi)=self.pos.caixa_local(&self.quadro,l,h).map_err(|_|ErroPeca::Geometria)?;
        self.a.caixa_racional(lo,hi,novo).map_err(|_|ErroPeca::Geometria)
    }
    pub fn face_terminal_caixa(&self,l:Voxel,h:Voxel,el:Voxel,eh:Voxel)->Result<MateriaArco,ErroPeca>{
        let a=self.pos.caixa_local(&self.quadro,l,h).map_err(|_|ErroPeca::Geometria)?;
        let b=self.pos.caixa_local(&self.quadro,el,eh).map_err(|_|ErroPeca::Geometria)?;
        Ok(self.a.face_terminal_local(a,b))
    }
}
pub fn contra_fracionaria(a:&PecaFracionaria,b:&PecaFracionaria,t:Instante,bits:u32,max:u64)->Result<(GuardaCurva,u64),ErroPeca>{
    if b.fim()?<=t&&b.separacao_por_plano(a,bits)?{return Ok((GuardaCurva::Livre,0));}
    let Some(x)=a.certificar(t,bits)?else{return Ok((GuardaCurva::Livre,0));};
    let Some(y)=b.certificar(t,bits)?else{return Ok((GuardaCurva::Livre,0));};
    buscar(&x,y.limites(),max,|l,h|y.caixa(l,h,false))
}
/// Prova mista: só a separação analítica usa trajeto convertido.
/// Fora dela, consultar o corpo legado ORIGINAL em seu relógio.
pub fn contra_fracionaria_inteira(a:&PecaFracionaria,b:&PecaUniverso,t:Instante,bits:u32,max:u64)->Result<(GuardaCurva,u64),ErroPeca>{
    if a.identidade().1==b.identidade().1&&b.fim()?<=t&&PecaFracionaria::de_inteira(b)?.separacao_por_plano(a,bits)?{return Ok((GuardaCurva::Livre,0));}
    let Some(x)=a.certificar(t,bits)?else{return Ok((GuardaCurva::Livre,0));};
    let Some(y)=b.certificar(t,bits)?else{return Ok((GuardaCurva::Livre,0));};
    buscar(&x,y.limites(),max,|l,h|y.caixa(l,h,false))
}
pub fn contra_fracionaria_interrompida(a:&PecaFracionaria,b:&PecaInterrompida,t:Instante,bits:u32,max:u64)->Result<(GuardaCurva,u64),ErroPeca>{
    if a.identidade().1==b.identidade().1&&b.fim()<=t&&PecaFracionaria::de_inteira(&b.original)?.interromper(b.fim())?.separacao_por_plano(a,bits)?{return Ok((GuardaCurva::Livre,0));}
    let Some(x)=a.certificar(t,bits)?else{return Ok((GuardaCurva::Livre,0));};
    let Some(y)=b.certificar(t,bits)?else{return Ok((GuardaCurva::Livre,0));};
    buscar(&x,y.limites(),max,|l,h|y.caixa(l,h,false))
}
/// Leitura única dos três tipos temporais sem converter matéria
/// histórica (inclusive a expressão original de uma peça cortada).
#[derive(Clone,Copy)]
pub enum PecaMaterialRef<'a>{Inteira(&'a PecaUniverso),Cortada(&'a PecaInterrompida),Fracionaria(&'a PecaFracionaria)}
impl PecaMaterialRef<'_>{
    pub fn identidade(&self)->(u64,u64,u64,Instante){match self{Self::Inteira(x)=>x.identidade(),Self::Cortada(x)=>x.identidade(),Self::Fracionaria(x)=>x.identidade()}}
    pub fn inicio(&self)->Result<Instante,ErroPeca>{match self{Self::Inteira(x)=>x.inicio(),Self::Cortada(x)=>x.inicio(),Self::Fracionaria(x)=>x.inicio()}}
    pub fn fim(&self)->Result<Instante,ErroPeca>{match self{Self::Inteira(x)=>x.fim(),Self::Cortada(x)=>Ok(x.fim()),Self::Fracionaria(x)=>x.fim()}}
    pub fn certificar(&self,t:Instante,bits:u32)->Result<Option<PrefixoPeca>,ErroPeca>{match self{Self::Inteira(x)=>x.certificar(t,bits),Self::Cortada(x)=>x.certificar(t,bits),Self::Fracionaria(x)=>x.certificar(t,bits)}}
}
pub enum PrefixoPeca{Arco(PrefixoCurvo),Reta(PrefixoReta),Fracionaria(PrefixoFracionario)}
impl PrefixoPeca{
    pub fn limites(&self)->(Voxel,Voxel){match self{Self::Arco(a)=>a.limites(),Self::Reta(a)=>a.limites(),Self::Fracionaria(a)=>a.limites()}}
    pub(super) fn limite_terminal(&self)->Result<super::upro_pose_curva::LimiteDiscoAnalitico,ErroPeca>{match self{
        Self::Arco(a)=>a.limite_terminal().map_err(|_|ErroPeca::Geometria),
        Self::Reta(a)=>a.limite_terminal().map_err(|_|ErroPeca::Geometria),
        Self::Fracionaria(a)=>a.limite_terminal()
    }}
    pub fn caixa(&self,l:Voxel,h:Voxel,novo:bool)->Result<MateriaArco,ErroPeca>{match self{
        Self::Arco(a)=>a.caixa(l,h,novo).map_err(|_|ErroPeca::Geometria),Self::Reta(a)=>a.caixa(l,h,novo).map_err(|_|ErroPeca::Geometria),Self::Fracionaria(a)=>a.caixa(l,h,novo)}}
    pub fn face_terminal(&self,a:Voxel,b:Voxel)->Result<MateriaArco,ErroPeca>{
        if a.x.abs_diff(b.x).checked_add(a.y.abs_diff(b.y)).and_then(|x|x.checked_add(a.z.abs_diff(b.z)))!=Some(1){return Err(ErroPeca::Geometria);}
        match self{Self::Arco(x)=>x.face_terminal(a,b).map_err(|_|ErroPeca::Geometria),Self::Reta(x)=>x.face_terminal(a,b).map_err(|_|ErroPeca::Geometria),Self::Fracionaria(x)=>x.face_terminal_caixa(a,a,b,b)}
    }
    pub fn face_terminal_caixa(&self,l:Voxel,h:Voxel,dir:[i64;3])->Result<MateriaArco,ErroPeca>{
        if dir.iter().map(|x|x.unsigned_abs()).sum::<u64>()!=1{return Err(ErroPeca::Geometria);}
        let el=l.deslocar(dir[0],dir[1],dir[2]).ok_or(ErroPeca::Capacidade)?;
        let eh=h.deslocar(dir[0],dir[1],dir[2]).ok_or(ErroPeca::Capacidade)?;
        match self{Self::Arco(x)=>x.face_terminal_caixa(l,h,el,eh).map_err(|_|ErroPeca::Geometria),Self::Reta(x)=>x.face_terminal_caixa(l,h,el,eh).map_err(|_|ErroPeca::Geometria),Self::Fracionaria(x)=>x.face_terminal_caixa(l,h,el,eh)}
    }
    pub fn material_novo(&self,p:Voxel)->Result<MateriaArco,ErroPeca>{self.caixa(p,p,true)}
}
fn inter((a,b):(Voxel,Voxel),(c,d):(Voxel,Voxel))->Option<(Voxel,Voxel)>{
    let l=Voxel::novo(a.x.max(c.x),a.y.max(c.y),a.z.max(c.z));let h=Voxel::novo(b.x.min(d.x),b.y.min(d.y),b.z.min(d.z));
    if l.x>h.x||l.y>h.y||l.z>h.z{None}else{Some((l,h))}
}
fn buscar<F>(a:&PrefixoPeca,lim:(Voxel,Voxel),max:u64,b:F)->Result<(GuardaCurva,u64),ErroPeca>
where F:Fn(Voxel,Voxel)->Result<MateriaArco,ErroPeca>{
    use MateriaArco::*;let Some(lim)=inter(lim,a.limites())else{return Ok((GuardaCurva::Livre,0));};
    let mut pilha=vec![lim];let mut n=0;let mut inc=false;
    while let Some((l,h))=pilha.pop(){
        if n>=max{return Ok((GuardaCurva::Indeterminada,n));}n+=1;
        if b(l,h)?==Fora||a.caixa(l,h,true)?==Fora{continue;}
        let v=[l.x,l.y,l.z];let z=[h.x,h.y,h.z];let d=std::array::from_fn::<_,3,_>(|i|z[i].abs_diff(v[i]));
        let m=std::array::from_fn::<_,3,_>(|i|i64::try_from(i128::from(v[i])+i128::from(d[i]/2)).unwrap());
        let q=Voxel::novo(m[0],m[1],m[2]);let x=a.material_novo(q)?;let y=b(q,q)?;
        if x==Dentro&&y==Dentro{return Ok((GuardaCurva::Colisao{voxel:q},n));}
        if l==h{if x!=Fora&&y!=Fora{inc=true;}continue;}
        let k=(0..3).max_by_key(|&i|d[i]).unwrap();let(mut he,mut ld)=(z,v);he[k]=m[k];ld[k]=m[k]+1;
        let v=|p:[i64;3]|Voxel::novo(p[0],p[1],p[2]);pilha.push((v(ld),h));pilha.push((l,v(he)));
    }
    Ok((if inc{GuardaCurva::Indeterminada}else{GuardaCurva::Livre},n))
}
pub fn contra_peca(a:&PecaUniverso,b:&PecaUniverso,t:Instante,bits:u32,max:u64)->Result<(GuardaCurva,u64),ErroPeca>{
    if b.fim()?<=t&&b.separacao_por_plano(a,bits)?{return Ok((GuardaCurva::Livre,0));}
    let Some(x)=a.certificar(t,bits)?else{return Ok((GuardaCurva::Livre,0));};
    let Some(y)=b.certificar(t,bits)?else{return Ok((GuardaCurva::Livre,0));};
    buscar(&x,y.limites(),max,|l,h|y.caixa(l,h,false))
}
/// S322: encontro de matéria nova simultânea em prefixos
/// temporais. A interseção é monótona porque as peças acumulam
/// voxels, não transladam matéria já constituída. Localizar o
/// primeiro quantum de interpenetração por provas de ambos os
/// lados. NÃO resolve competição por ordem de ID nem autoriza
/// publicar o quantum de colisão.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ConflitoTemporal{LivreAte(Instante),Colisao{primeiro:Instante,voxel:Voxel},Refinar{inicio:Instante,fim:Instante}}
pub fn primeiro_conflito(a:&PecaUniverso,b:&PecaUniverso,fim:Instante,max:u64)->Result<ConflitoTemporal,ErroPeca>{
    let inicio=a.inicio()?.max(b.inicio()?);
    if fim<inicio{return Ok(ConflitoTemporal::LivreAte(fim));}
    let prova=|t:Instante|->Result<GuardaCurva,ErroPeca>{
        for bits in [96,192,384]{
            let x=contra_peca(a,b,t,bits,max)?.0;let y=contra_peca(b,a,t,bits,max)?.0;
            if matches!(x,GuardaCurva::Colisao{..}){return Ok(x);}
            if matches!(y,GuardaCurva::Colisao{..}){return Ok(y);}
            if x==GuardaCurva::Livre&&y==GuardaCurva::Livre{return Ok(GuardaCurva::Livre);}
        }
        Ok(GuardaCurva::Indeterminada)
    };
    primeiro_conflito_por_prova(inicio,fim,prova)
}
/// S345: mesma busca em peças com histórico e duração parcial.
pub fn primeiro_conflito_fracionario(a:&PecaFracionaria,b:&PecaFracionaria,fim:Instante,max:u64)->Result<ConflitoTemporal,ErroPeca>{
    let inicio=a.inicio()?.max(b.inicio()?);
    if fim<inicio{return Ok(ConflitoTemporal::LivreAte(fim));}
    let prova=|t:Instante|->Result<GuardaCurva,ErroPeca>{
        for bits in [96,192,384]{
            let x=contra_fracionaria(a,b,t,bits,max)?.0;let y=contra_fracionaria(b,a,t,bits,max)?.0;
            if matches!(x,GuardaCurva::Colisao{..}){return Ok(x);}
            if matches!(y,GuardaCurva::Colisao{..}){return Ok(y);}
            if x==GuardaCurva::Livre&&y==GuardaCurva::Livre{return Ok(GuardaCurva::Livre);}
        }Ok(GuardaCurva::Indeterminada)
    };
    primeiro_conflito_por_prova(inicio,fim,prova)
}
fn primeiro_conflito_por_prova<F>(inicio:Instante,fim:Instante,prova:F)->Result<ConflitoTemporal,ErroPeca>
where F:Fn(Instante)->Result<GuardaCurva,ErroPeca>{
    let mut w=match prova(fim)?{
        GuardaCurva::Livre=>return Ok(ConflitoTemporal::LivreAte(fim)),
        GuardaCurva::Indeterminada=>return Ok(ConflitoTemporal::Refinar{inicio,fim}),
        GuardaCurva::Colisao{voxel}=>voxel
    };
    let(mut l,mut h)=(inicio.femtossegundos(),fim.femtossegundos());
    // Antes do início comum, uma das peças ainda não existe;
    // no início pode haver contato de uma ponta já crescida com
    // disco inicial de outra: consultar o limite inclusivo.
    while l<h{
        let m=l+(h-l)/2;let t=Instante::de_femtossegundos(m);
        match prova(t)?{
            GuardaCurva::Livre=>l=m+1,
            GuardaCurva::Colisao{voxel}=>{h=m;w=voxel;},
            GuardaCurva::Indeterminada=>return Ok(ConflitoTemporal::Refinar{inicio:Instante::de_femtossegundos(l),fim:Instante::de_femtossegundos(h)})
        }
    }
    let primeiro=Instante::de_femtossegundos(l);
    // O último testemunho deve ser desse quantum; não reutilizar
    // voxel de um futuro que só depois passou a ocupar.
    match prova(primeiro)?{
        GuardaCurva::Colisao{voxel}=>Ok(ConflitoTemporal::Colisao{primeiro,voxel}),
        GuardaCurva::Indeterminada=>Ok(ConflitoTemporal::Refinar{inicio:primeiro,fim:primeiro}),
        _=>{let _=w;Err(ErroPeca::Geometria)}
    }
}
/// S345: testemunho local de substituição de um par concorrente.
/// Somente uma peça anterior possui matéria até agora, outra é
/// proposta ainda não iniciada. Nenhuma mutação nem aprovação
/// contra terceiros/Ustr nesta etapa. Ambas novas decisões
/// precisam manter identidade, junção e prefixos, sem retroação.
#[derive(Clone,Debug)]
pub struct ReavaliacaoFracionaria{pub prefixo:PecaFracionaria,pub a:PecaFracionaria,pub b:PecaFracionaria,pub conflito_anterior:Instante}
pub fn certificar_reavaliacao_fracionaria(a:&PecaFracionaria,b:&PecaFracionaria,agora:Instante,na:PecaFracionaria,nb:PecaFracionaria,max:u64)->Result<Option<ReavaliacaoFracionaria>,ErroPeca>{
    if a.upro==b.upro||a.inicio()?>=agora||a.fim()?<=agora||b.inicio()?!=agora{return Err(ErroPeca::Tempo);}
    let max_fim=a.fim()?.max(b.fim()?);
    let ConflitoTemporal::Colisao{primeiro,..}=primeiro_conflito_fracionario(a,b,max_fim,max)?else{return Ok(None);};
    if primeiro<=agora{return Ok(None);}
    let prefixo=a.interromper(agora)?;
    if na.upro!=a.upro||na.ramo!=a.ramo||na.id==a.id||na.epoca!=a.epoca||nb.upro!=b.upro||nb.ramo!=b.ramo||nb.epoca!=b.epoca||
       na.id==nb.id||nb.id==a.id||na.inicio()?!=agora||nb.inicio()?!=agora||*na.prefixo()!=prefixo.trajeto_ao_fim()?||nb.prefixo()!=b.prefixo(){return Err(ErroPeca::Geometria);}
    let fim=na.fim()?.max(nb.fim()?);
    if contra_fracionaria(&na,&prefixo,fim,192,max)?.0!=GuardaCurva::Livre||
       contra_fracionaria(&nb,&prefixo,fim,192,max)?.0!=GuardaCurva::Livre||
       contra_fracionaria(&prefixo,&nb,fim,192,max)?.0!=GuardaCurva::Livre{return Ok(None);}
    if !matches!(primeiro_conflito_fracionario(&na,&nb,fim,max)?,ConflitoTemporal::LivreAte(t) if t==fim){return Ok(None);}
    Ok(Some(ReavaliacaoFracionaria{prefixo,a:na,b:nb,conflito_anterior:primeiro}))
}
/// S339: não confundir o prefixo já materializado no instante
/// da nova proposta com a matéria que outra ponta ainda poderá
/// constituir. Colisão contra o primeiro é obstáculo existente;
/// interpenetração apenas em futuro exige reavaliação de ambas,
/// jamais premiar quem apresentou a proposta mais cedo.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GuardaAssincrona{Livre,ObstaculoExistente{voxel:Voxel},Concorrencia{primeiro:Instante,voxel:Voxel},Refinar}
pub fn guardar_contra_ativa(a:&PecaUniverso,b:&PecaUniverso,t:Instante,fim:Instante,max:u64)->Result<GuardaAssincrona,ErroPeca>{
    if a.inicio()?!=t||a.fim()?!=fim||b.inicio()?>t||b.fim()?<=t||a.identidade().1==b.identidade().1{return Err(ErroPeca::Tempo);}
    let mut prefixo_livre=false;
    for bits in [96,192,384]{
        let novo=a.certificar(fim,bits)?.ok_or(ErroPeca::Tempo)?;
        let Some(velho)=b.certificar(t,bits)?else{prefixo_livre=true;break;};
        match buscar(&novo,velho.limites(),max,|l,h|velho.caixa(l,h,false))?.0{
            GuardaCurva::Livre=>{prefixo_livre=true;break;},
            GuardaCurva::Colisao{voxel}=>return Ok(GuardaAssincrona::ObstaculoExistente{voxel}),
            GuardaCurva::Indeterminada=>{}
        }
    }
    match primeiro_conflito(a,b,fim,max)?{
        ConflitoTemporal::LivreAte(_)=>Ok(GuardaAssincrona::Livre),
        ConflitoTemporal::Colisao{primeiro,voxel} if prefixo_livre=>Ok(GuardaAssincrona::Concorrencia{primeiro,voxel}),
        _=>Ok(GuardaAssincrona::Refinar)
    }
}
pub fn contra_cilindro(a:&PrefixoPeca,b:TrechoUpro,max:u64)->Result<(GuardaCurva,u64),ErroPeca>{
    let c=b.caixa_material().map_err(|_|ErroPeca::Geometria)?;
    buscar(a,(c.min(),c.max()),max,|l,h|{
        if b.caixa_fora(l,h){return Ok(MateriaArco::Fora);}
        if l==h{return Ok(if b.contem(l).map_err(|_|ErroPeca::Geometria)?{MateriaArco::Dentro}else{MateriaArco::Fora});}
        Ok(MateriaArco::Refinar)
    })
}
pub fn contra_ustr(a:&PrefixoPeca,m:&impl FonteMaterialUstr,lado:UtrdAuditiva,max:u64)->Result<(GuardaCurva,u64,Option<u64>),ErroPeca>{
    let lim=a.limites();let(l,h)=lim;
    if l.x>h.x||l.y>h.y||l.z>h.z{return Ok((GuardaCurva::Livre,0,None));}
    let r=l.x.abs_diff(h.x).checked_add(l.y.abs_diff(h.y)).and_then(|x|x.checked_add(l.z.abs_diff(h.z))).and_then(|x|i64::try_from(x).ok()).ok_or(ErroPeca::Capacidade)?;
    let mut n=0;let mut inc=None;
    let delta=|a:Voxel,b:Voxel|[i128::from(b.x)-i128::from(a.x),i128::from(b.y)-i128::from(a.y),i128::from(b.z)-i128::from(a.z)];
    // L1 cobre toda a caixa; l é só âncora do índice, não pose.
    for (id,f) in m.formas_relevantes(lado,l,r.max(1)).map_err(|_|ErroPeca::Material)?{
        let centro=f.centro();
        let ns=f.prolongamentos().iter().map(|p|match p.extremidade{
            Extremidade::Livre{ponta}=>delta(centro,ponta).map(|v|2*v),Extremidade::ContatoCandidato{vizinho}=>delta(centro,vizinho)
        }).collect::<Vec<_>>();
        let(g,k)=buscar(a,lim,max.saturating_sub(n),|l,h|{
            if caixa_fora_soma(centro,l,h)&&ns.iter().all(|&v|caixa_fora_frusto(centro,v,l,h)){return Ok(MateriaArco::Fora);}
            if l!=h{return Ok(MateriaArco::Refinar);}
            let(s,ps)=f.material(l,USTR_FRONTEIRA_INICIAL).map_err(|_|ErroPeca::Material)?;
            Ok(if s==OcupacaoCandidata::Dentro||ps.iter().any(|x|x.1==OcupacaoCandidata::Dentro){MateriaArco::Dentro}
                else if s==OcupacaoCandidata::Indeterminado||ps.iter().any(|x|x.1==OcupacaoCandidata::Indeterminado){MateriaArco::Refinar}
                else{MateriaArco::Fora})
        })?;
        n+=k;
        match g{GuardaCurva::Colisao{..}=>return Ok((g,n,Some(id))),GuardaCurva::Indeterminada=>inc=Some(id),_=>{}}
    }
    Ok((if inc.is_some(){GuardaCurva::Indeterminada}else{GuardaCurva::Livre},n,inc))
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{upro_geometria::Espessura,upro_tateamento::EscalaAngular,upro_pose_curva::QuadroCurvo,
        malha_snapshot_indice::MalhaRegionalIndexada,malha_snapshot_ril::SnapshotMalhaCandidata};
    #[test]
    fn s322_conflito_simultaneo_em_dois_prefixos(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let v=Voxel::novo;
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let r=QuadroCurvo::de_eixos([[-1,0,0],[0,1,0],[0,0,1]]).unwrap();let t=Instante::de_femtossegundos(100);
        let a=PecaUniverso::nova(1,10,0,t,TrajetoAnalitico::novo(v(0,0,0),esc,e),PassoPose{quadro:q,k0:0,k1:1,pm:1}).unwrap();
        let b=PecaUniverso::nova(2,11,0,t,TrajetoAnalitico::novo(v(2,0,0),esc,e),PassoPose{quadro:r,k0:0,k1:0,pm:1}).unwrap();
        let f=a.fim().unwrap();let anterior=Instante::de_femtossegundos(f.femtossegundos()-1);
        assert_eq!(primeiro_conflito(&a,&b,anterior,100000).unwrap(),ConflitoTemporal::LivreAte(anterior));
        let c=primeiro_conflito(&a,&b,f,100000).unwrap();
        let ConflitoTemporal::Colisao{primeiro,voxel}=c else{panic!("{c:?}")};assert_eq!(primeiro,f);
        let p=a.certificar(f,192).unwrap().unwrap();let q=b.certificar(f,192).unwrap().unwrap();
        assert_eq!(p.material_novo(voxel).unwrap(),MateriaArco::Dentro);assert_eq!(q.material_novo(voxel).unwrap(),MateriaArco::Dentro);
        let d=primeiro_conflito(&b,&a,f,100000).unwrap();assert!(matches!(d,ConflitoTemporal::Colisao{primeiro,..} if primeiro==f));
        println!("S322 conflito simultâneo {} fs, anterior livre, os dois IDs reavaliam; voxel {:?}",primeiro.femtossegundos(),voxel);
    }
    #[test]
    fn s345_ambos_reavaliam_conflito_assincrono_preservando_prefixo(){
        use super::super::{upro_arco_certificado::AnguloAnalitico,upro_crescimento_tempo::FS_PM_BASAL};
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let v=Voxel::novo;
        let qa=QuadroCurvo::de_eixos([[1,0,0],[0,-1,0],[0,0,1]]).unwrap();
        let qb=QuadroCurvo::de_eixos([[-1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let t=Instante::de_femtossegundos(100);let agora=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/2)).unwrap();
        let zero=AnguloAnalitico::grade(0);let um=AnguloAnalitico::grade(1);
        let a=PecaFracionaria::nova(1,10,0,t,TrajetoFracionario::novo(v(0,0,0),esc,e),PassoAngular{quadro:qa.clone(),inicio:zero.clone(),fim:zero.clone(),fs:FS_PM_BASAL}).unwrap();
        let b=PecaFracionaria::nova(2,11,0,agora,TrajetoFracionario::novo(v(2,800000,0),esc,e),PassoAngular{quadro:qb.clone(),inicio:zero.clone(),fim:zero.clone(),fs:FS_PM_BASAL}).unwrap();
        let f=b.fim().unwrap();
        let ConflitoTemporal::Colisao{primeiro,voxel}=primeiro_conflito_fracionario(&a,&b,f,100000).unwrap()else{panic!("esperava interpenetração");};
        assert!(primeiro>agora);
        assert_eq!(primeiro_conflito_fracionario(&a,&b,Instante::de_femtossegundos(primeiro.femtossegundos()-1),100000).unwrap(),ConflitoTemporal::LivreAte(Instante::de_femtossegundos(primeiro.femtossegundos()-1)));
        let clip=a.interromper(agora).unwrap();
        let na=PecaFracionaria::nova(3,10,0,t,clip.trajeto_ao_fim().unwrap(),PassoAngular{quadro:qa,inicio:zero.clone(),fim:um.clone(),fs:FS_PM_BASAL}).unwrap();
        let nb=PecaFracionaria::nova(4,11,0,agora,b.prefixo().clone(),PassoAngular{quadro:qb,inicio:zero,fim:um,fs:FS_PM_BASAL}).unwrap();
        let r=certificar_reavaliacao_fracionaria(&a,&b,agora,na,nb,100000).unwrap().expect("ambas substitutas fisicamente livres");
        assert_eq!(r.conflito_anterior,primeiro);assert_eq!(r.prefixo.fim().unwrap(),agora);assert_eq!(r.a.inicio().unwrap(),agora);assert_eq!(r.b.inicio().unwrap(),agora);
        assert_eq!(r.prefixo.certificar(f,192).unwrap().unwrap().material_novo(v(1,0,0)).unwrap(),MateriaArco::Fora);
        assert_eq!(r.a.prefixo().comprimento_pm(),rug::Rational::from((1,2)));
        println!("S345 concorrência futura no voxel {:?} {:?}, ambas reavaliaram em {:?}; meia peça anterior retida, dois arcos substitutos certificados sem prioridade",voxel,primeiro,agora);
    }
    #[test]
    fn s344_peca_fracionaria_preserva_corpo_e_juncao_fisica(){
        use super::super::{upro_arco_certificado::AnguloAnalitico,upro_crescimento_tempo::FS_PM_BASAL};
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let v=Voxel::novo;
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let t=Instante::de_femtossegundos(100);let meio=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/2)).unwrap();
        let a=AnguloAnalitico::grade(0);let b=AnguloAnalitico::grade(1);let m=a.interpolar(&b,1,2).unwrap();
        let antiga=PecaUniverso::nova(1,10,0,t,TrajetoAnalitico::novo(v(0,0,0),esc,e),PassoPose{quadro:q.clone(),k0:0,k1:1,pm:1}).unwrap();
        let base=TrajetoFracionario::novo(v(0,0,0),esc,e);
        let p=PecaFracionaria::nova(1,10,0,t,base.clone(),PassoAngular{quadro:q.clone(),inicio:a.clone(),fim:b,fs:FS_PM_BASAL}).unwrap();
        let clip=p.interromper(meio).unwrap();assert_eq!(clip.fim().unwrap(),meio);assert_eq!(clip.identidade(),p.identidade());
        let fim=p.fim().unwrap();let mut n=0;
        for at in [t,meio,fim]{
            let ref0=antiga.certificar(at.min(meio),192).unwrap().unwrap();
            let c=clip.certificar(at,192).unwrap().unwrap();
            for x in [-1,0,1,2]{for y in [-400000,-100000,0,100000,400000]{for z in [-1,0,1]{
                let w=v(x,y,z);let a=ref0.material_novo(w).unwrap();let b=c.material_novo(w).unwrap();
                if a!=MateriaArco::Refinar&&b!=MateriaArco::Refinar{assert_eq!(a,b);n+=1;}
            }}}
        }
        assert!(n>100);
        assert_eq!(clip.certificar(fim,192).unwrap().unwrap().material_novo(v(1,0,0)).unwrap(),MateriaArco::Fora);
        let nova=PecaFracionaria::nova(2,10,0,t,clip.trajeto_ao_fim().unwrap(),PassoAngular{quadro:q.clone(),inicio:m.clone(),fim:m,fs:FS_PM_BASAL}).unwrap();
        assert_eq!(nova.inicio().unwrap(),meio);
        assert!(clip.separacao_por_plano(&nova,192).unwrap());
        assert_eq!(contra_fracionaria(&nova,&clip,nova.fim().unwrap(),192,100000).unwrap(),(GuardaCurva::Livre,0));
        let cap=nova.certificar(nova.fim().unwrap(),192).unwrap().unwrap();
        assert_eq!(cap.material_novo(v(1,0,0)).unwrap(),MateriaArco::Dentro);
        // Duplicação indevida do mesmo dono continua colidindo.
        let reta=PassoAngular{quadro:q,inicio:a.clone(),fim:a,fs:FS_PM_BASAL};
        let x=PecaFracionaria::nova(3,10,0,t,base.clone(),reta.clone()).unwrap();
        let y=PecaFracionaria::nova(4,10,0,t,base,reta).unwrap();
        assert!(!x.separacao_por_plano(&y,192).unwrap());
        assert!(matches!(contra_fracionaria(&x,&y,x.fim().unwrap(),192,100000).unwrap().0,GuardaCurva::Colisao{..}));
        println!("S344 {} consultas materiais decisivas iguais ao corpo anterior; meia peça congelada, reta simbólica em junção contínua, duplicata colidiu",n);
    }
    #[test]
    fn s341_interrupcao_preserva_pose_fracionaria_e_materia(){
        use super::super::upro_crescimento_tempo::FS_PM_BASAL;
        use rug::Rational;
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let v=Voxel::novo;
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let t=Instante::de_femtossegundos(100);let meio=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/2)).unwrap();
        for k in [0,1]{
            let a=PecaUniverso::nova(1,10,0,t,TrajetoAnalitico::novo(v(0,0,0),esc,e),PassoPose{quadro:q.clone(),k0:0,k1:k,pm:1}).unwrap();
            let fim=a.fim().unwrap();
            let inteira=a.certificar(fim,192).unwrap().unwrap();
            let cap=PecaInterrompida::nova(a.clone(),meio).unwrap();
            assert_eq!(cap.identidade(),a.identidade());assert_eq!(cap.fim(),meio);assert_eq!(cap.pose().comprimento_pm(),Rational::from((1,2)));
            let lo=cap.pose().certificar(96).unwrap();let hi=cap.pose().certificar(192).unwrap();
            for i in 0..3{
                assert!(lo.centro.coords[i].lo<=hi.centro.coords[i].lo&&lo.centro.coords[i].hi>=hi.centro.coords[i].hi);
                assert!(lo.tangente[i].lo<=hi.tangente[i].lo&&lo.tangente[i].hi>=hi.tangente[i].hi);
            }
            if k==0{
                assert_eq!(hi.centro.coords[0].lo,Rational::from((1,2)));assert_eq!(hi.centro.coords[0].hi,Rational::from((1,2)));
                assert_eq!(hi.tangente[0].lo,1);assert_eq!(hi.tangente[1].hi,0);
            }else{
                assert!(hi.centro.coords[0].lo>0&&hi.centro.coords[0].hi<Rational::from((1,2)));
                assert!(hi.centro.coords[1].lo>0&&hi.tangente[1].lo>0&&hi.tangente[0].hi<1);
            }
            assert_eq!(inteira.material_novo(v(1,0,0)).unwrap(),MateriaArco::Dentro);
            let depois=cap.certificar(fim,192).unwrap().unwrap();
            assert_eq!(depois.material_novo(v(1,0,0)).unwrap(),MateriaArco::Fora);
            let mut n=0;
            for at in [t,t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/4)).unwrap(),meio,fim]{
                let ref0=a.certificar(at.min(meio),192).unwrap().unwrap();let novo=cap.certificar(at,192).unwrap().unwrap();
                assert_eq!(ref0.limites(),novo.limites());
                for x in [-1,0,1,2]{for y in [-400000,-399999,0,399999,400000]{for z in [-400000,0,400000]{
                    let w=v(x,y,z);assert_eq!(ref0.material_novo(w).unwrap(),novo.material_novo(w).unwrap());n+=1;
                }}}
            }
            println!("S341 interrupção {} a 1/2 pm, {} consultas históricas iguais, futuro não cresce, tangente intervalar conservada",k,n);
        }
    }
    #[test]
    fn s339_concorrencia_assincrona_nao_vira_obstaculo_presente(){
        use super::super::upro_crescimento_tempo::FS_PM_BASAL;
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let v=Voxel::novo;
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let r=QuadroCurvo::de_eixos([[-1,0,0],[0,1,0],[0,0,1]]).unwrap();let t=Instante::de_femtossegundos(100);
        let meio=t.somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/2)).unwrap();
        let b=PecaUniverso::nova(1,10,0,t,TrajetoAnalitico::novo(v(0,0,0),esc,e),PassoPose{quadro:q,k0:0,k1:1,pm:1}).unwrap();
        let a=PecaUniverso::nova(2,11,0,meio,TrajetoAnalitico::novo(v(2,0,0),esc,e),PassoPose{quadro:r.clone(),k0:0,k1:0,pm:1}).unwrap();
        let f=a.fim().unwrap();
        let g=guardar_contra_ativa(&a,&b,meio,f,100000).unwrap();
        let GuardaAssincrona::Concorrencia{primeiro,voxel}=g else{panic!("{g:?}")};
        assert!(primeiro>meio&&primeiro<=f);
        assert_eq!(primeiro_conflito(&a,&b,Instante::de_femtossegundos(primeiro.femtossegundos()-1),100000).unwrap(),ConflitoTemporal::LivreAte(Instante::de_femtossegundos(primeiro.femtossegundos()-1)));
        assert!(matches!(primeiro_conflito(&b,&a,primeiro,100000).unwrap(),ConflitoTemporal::Colisao{primeiro:p,..} if p==primeiro));
        let bom=PecaUniverso::nova(3,12,0,meio,TrajetoAnalitico::novo(v(3,0,0),esc,e),PassoPose{quadro:r,k0:0,k1:0,pm:1}).unwrap();
        assert_eq!(guardar_contra_ativa(&bom,&b,meio,bom.fim().unwrap(),100000).unwrap(),GuardaAssincrona::Livre);
        println!("S339 relógios defasados: decisão {:?}, primeiro quantum compartilhado {:?}, voxel {:?}; outro avanço livre; não atribuir colisão à matéria ainda inexistente",meio,primeiro,voxel);
    }
    #[test]
    fn s321_tateamento_retorna_direcao_com_corpo_real(){
        use super::super::{upro_tateamento::{Tateador,ResultadoSonda},upro_direcao_local::Permissao,upro_arco_certificado::teto_curvatura};
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let v=Voxel::novo;
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,-1,0],[0,0,1]]).unwrap();
        let t=Instante::de_femtossegundos(100);let mut traj=TrajetoAnalitico::novo(v(0,0,0),esc,e);
        // Controle adversarial de tangência: DOIS tubos da seção
        // física 0,8 µm, não um raio ou obstáculo reduzido. O segundo
        // começa no próximo pm e sua borda toca o tubo axial.
        let ob=TrechoUpro::novo(v(1,800000,0),v(1000,800000,0),e).unwrap();
        let contato=v(1,400000,0);assert!(ob.contem(contato).unwrap());
        // Lado escolhido antes de qualquer sonda (afastar-se do
        // obstáculo paralelo), sem trocar o plano após resultado.
        let mut tat=Tateador::novo(esc);let mut pecas=vec![];
        for passo in 0..3{
            let k0=tat.estado().grau;let teto=teto_curvatura(esc,k0,e).unwrap();let mut escolhida=None;
            let res=tat.propor_ate(teto,||7,|s|{
                let a=PecaUniverso::nova(1+passo,1,0,t,traj.clone(),PassoPose{quadro:q.clone(),k0,k1:s.grau,pm:1}).unwrap();
                let f=a.fim().unwrap();let p=a.certificar(f,192).unwrap().unwrap();
                let(g,n)=contra_cilindro(&p,ob,100000).unwrap();println!("S321 passo={} sonda={:?} guarda obstáculo={:?} caixas={}",passo,s,g,n);
                if passo==0&&s.grau==0{assert!(matches!(g,GuardaCurva::Colisao{..}));}
                if g==GuardaCurva::Livre{
                    for b in &pecas{assert_eq!(contra_peca(&a,b,f,192,1000).unwrap().0,GuardaCurva::Livre);}
                    escolhida=Some(a);Permissao::Livre
                }else if g==GuardaCurva::Indeterminada{Permissao::Indeterminada}else{Permissao::Impedida}
            }).unwrap();
            let ResultadoSonda::Proposta(s)=res else{panic!("S321 sem prova para {res:?}")};
            assert_eq!(s.grau,if passo==0{1}else{0});if passo==0{assert_eq!(s.lado,Some(7));}
            let a=escolhida.unwrap();traj=a.trajeto_ao_fim().unwrap();
            tat.confirmar_avanco(s).unwrap();pecas.push(a);
        }
        assert_eq!(tat.estado().grau,0);assert_eq!(traj.comprimento_pm(),3);
        println!("S321 desvio, recuperação da direção original, reta subsequente, matéria do obstáculo e do próprio tubo preservadas");
    }
    #[test]
    fn s317_face_terminal_nao_arredonda_pose(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let v=Voxel::novo;
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();let t=Instante::de_femtossegundos(1);
        let traj=TrajetoAnalitico::novo(v(0,0,0),esc,e);
        let a=PecaUniverso::nova(1,10,0,t,traj.clone(),PassoPose{quadro:q.clone(),k0:0,k1:1,pm:1}).unwrap();
        // p=(1,-100000,0) entra durante arco; cap ainda
        // fracionário; a face p→(2,-100000,0) cruza cap cheio.
        let fim=a.fim().unwrap();let p=v(1,-100000,0);let ext=v(2,-100000,0);
        for bits in [96,192]{
            let m=a.certificar(fim,bits).unwrap().unwrap();
            assert_eq!(m.material_novo(p).unwrap(),MateriaArco::Dentro);
            assert_eq!(m.caixa(ext,ext,false).unwrap(),MateriaArco::Fora);
            assert_eq!(m.face_terminal(p,ext).unwrap(),MateriaArco::Dentro);
            // Face lateral longe do raio e atrás do terminal.
            assert_eq!(m.face_terminal(v(1,400001,0),v(2,400001,0)).unwrap(),MateriaArco::Fora);
        }
        let b=PecaUniverso::nova(2,10,0,t,traj,PassoPose{quadro:q,k0:0,k1:0,pm:5}).unwrap();
        let m=b.certificar(b.fim().unwrap(),128).unwrap().unwrap();
        for y in [-400001,-400000,-100000,0,100000,400000,400001]{
            let p=v(5,y,0);let ext=v(6,y,0);
            let d=if y.abs()<=400000{MateriaArco::Dentro}else{MateriaArco::Fora};
            assert_eq!(m.face_terminal(p,ext).unwrap(),d);
        }
        println!("S317 disco analítico cap cruza face de voxel real, mesma classificação frontal da reta axial; não prova exposição");
    }
    #[test]
    fn s315_separacao_nao_adjacente_sem_excecao_de_dono(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();
        let t=Instante::de_femtossegundos(1);
        let traj=TrajetoAnalitico::novo(Voxel::novo(0,0,0),esc,e);
        let a=PecaUniverso::nova(15,1495,0,t,traj.clone(),PassoPose{quadro:q.clone(),k0:0,k1:1,pm:1}).unwrap();
        let b=PecaUniverso::nova(16,1495,0,t,a.trajeto_ao_fim().unwrap(),PassoPose{quadro:q.clone(),k0:1,k1:2,pm:1}).unwrap();
        let c=PecaUniverso::nova(17,1495,0,t,b.trajeto_ao_fim().unwrap(),PassoPose{quadro:q.clone(),k0:2,k1:3,pm:1}).unwrap();
        assert!(!a.precede_por_juncao(&c).unwrap());
        for bits in [96,192]{
            assert!(a.separacao_por_plano(&c,bits).unwrap());
            assert_eq!(contra_peca(&c,&a,c.fim().unwrap(),bits,1).unwrap(),(GuardaCurva::Livre,0));
        }
        // Mesmo dono/época, corpo duplicado não contém o prefixo
        // físico; guarda geral continua obrigatória e acha colisão.
        let d=PecaUniverso::nova(18,1495,0,t,traj,PassoPose{quadro:q.clone(),k0:0,k1:1,pm:1}).unwrap();
        assert!(!a.separacao_por_plano(&d,128).unwrap());
        assert!(matches!(contra_peca(&d,&a,a.fim().unwrap(),128,10000).unwrap().0,GuardaCurva::Colisao{..}));
        // Mudança legítima do plano na tangente comum: certificado
        // restrito deve declinar (não falso livre, nem falso colisão).
        let r=QuadroCurvo::de_eixos([[1,0,0],[0,0,1],[0,1,0]]).unwrap();
        let back=PecaUniverso::nova(19,1495,0,t,a.trajeto_ao_fim().unwrap(),PassoPose{quadro:q,k0:1,k1:0,pm:1}).unwrap();
        let z=PecaUniverso::nova(20,1495,0,t,back.trajeto_ao_fim().unwrap(),PassoPose{quadro:r,k0:0,k1:1,pm:1}).unwrap();
        assert!(!a.separacao_por_plano(&z,128).unwrap());
        println!("S315 separação não adjacente certificada, duplicata colidiu e mudança de plano declinada");
    }
    #[test]
    fn s313_pecas_mistas_pose_real(){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();
        let q=QuadroCurvo::de_eixos([[0,-1,0],[0,0,-1],[1,0,0]]).unwrap();
        let p=Voxel::novo(-5576482585,6483410815,-68535427);
        let epoca=Instante::de_femtossegundos(25245235926194641877);
        let traj=TrajetoAnalitico::novo(p,esc,e);
        let a=PecaUniverso::nova(1,1495,0,epoca,traj.clone(),PassoPose{quadro:q.clone(),k0:0,k1:1,pm:1}).unwrap();
        let duplicata=PecaUniverso::nova(4,1495,0,epoca,traj,PassoPose{quadro:q.clone(),k0:0,k1:1,pm:1}).unwrap();
        let f=a.fim().unwrap();
        let m=a.certificar(f,192).unwrap().unwrap();
        let w=p.deslocar(0,-1,100000).unwrap();let(l,h)=m.limites();assert!(l.x<=w.x&&w.x<=h.x&&l.y<=w.y&&w.y<=h.y&&l.z<=w.z&&w.z<=h.z);
        assert_eq!(m.material_novo(w).unwrap(),MateriaArco::Dentro);
        assert!(!a.precede_por_juncao(&duplicata).unwrap());
        if let GuardaCurva::Colisao{voxel}=contra_peca(&duplicata,&a,f,128,10000).unwrap().0{
            assert_eq!(m.material_novo(voxel).unwrap(),MateriaArco::Dentro);
        }else{panic!("duplicata não pode ser admitida");}
        let anterior=TrechoUpro::novo(p.deslocar(0,1000000,0).unwrap(),p,e).unwrap();
        let Ok(path)=std::env::var("V21_MALHA_SNAPSHOT_LEITURA")else{return;};
        let ix=MalhaRegionalIndexada::nova(SnapshotMalhaCandidata::ler(&std::fs::read(path).unwrap()).unwrap());
        let g=contra_ustr(&m,&ix,UtrdAuditiva::Esquerda,100000).unwrap();assert_eq!(g.0,GuardaCurva::Livre);
        println!("S313 primeira peça mesma matéria real Ustr {:?}",g);
        for k in [0,1,2]{
            let b=PecaUniverso::nova(2+k,1495,0,epoca,a.trajeto_ao_fim().unwrap(),PassoPose{quadro:q.clone(),k0:1,k1:k,pm:1}).unwrap();
            let fim=b.fim().unwrap();assert_eq!(b.inicio().unwrap(),f);
            assert!(a.precede_por_juncao(&b).unwrap());assert_eq!(contra_peca(&b,&a,fim,128,100).unwrap(),(GuardaCurva::Livre,0));
            let m=b.certificar(fim,128).unwrap().unwrap();
            let g=contra_ustr(&m,&ix,UtrdAuditiva::Esquerda,100000).unwrap();
            let c=contra_cilindro(&m,anterior,100000).unwrap();
            println!("S313 sonda segundo passo grau={} limites {:?} Ustr {:?} cilindro histórico {:?}",k,m.limites(),g,c);
            if let GuardaCurva::Colisao{voxel}=g.0{assert_eq!(m.material_novo(voxel).unwrap(),MateriaArco::Dentro);assert!(!ix.material_em(UtrdAuditiva::Esquerda,voxel).unwrap().certos.is_empty());}
            if let GuardaCurva::Colisao{voxel}=c.0{assert_eq!(m.material_novo(voxel).unwrap(),MateriaArco::Dentro);assert!(anterior.contem(voxel).unwrap());}
            // diagnóstico de guardas, não seleção posterior por sucesso
        }
    }
}

/// S483: peças preservam o trajeto original e o corte em fs,
/// nunca repõem a parte planejada que não se formou. Não
/// serializar uma caixa/pose aproximada como matéria.
fn put_peca(b:&mut Vec<u8>,p:&[u8],max:usize)->Option<()>{
    if b.len().checked_add(8)?.checked_add(p.len())?>max{return None;}b.extend((p.len()as u64).to_le_bytes());b.extend(p);Some(())
}
fn get_peca(l:&mut super::ustr_encaminhamento::LeitorSinal<'_>)->Option<Vec<u8>>{let n=usize::try_from(l.u64()?).ok()?;Some(l.ler(n)?.to_vec())}
fn id_peca(b:&mut Vec<u8>,(id,u,r,t):(u64,u64,u64,Instante)){for x in [id,u,r]{b.extend(x.to_le_bytes());}b.extend(t.femtossegundos().to_le_bytes());}
impl PecaUniverso{
    pub(crate) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        let mut b=b"V21PEC01".to_vec();id_peca(&mut b,self.identidade());
        let full=self.trajeto_ao_fim().ok()?;let p=full.passos().last()?;
        put_peca(&mut b,&self.prefixo().checkpoint(max)?,max)?;
        put_peca(&mut b,&super::upro_pose_curva::cod_passo_pose(p)?,max)?;
        Some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],max:usize,max_n:u64)->Option<Self>{
        if d.len()>max{return None;}let mut l=super::ustr_encaminhamento::LeitorSinal::novo(d);if l.ler(8)?!=b"V21PEC01"{return None;}
        let(id,u,r,t)=(l.u64()?,l.u64()?,l.u64()?,l.instante()?);
        let pref=TrajetoAnalitico::restaurar_checkpoint(&get_peca(&mut l)?,max,max_n)?;
        let passo=super::upro_pose_curva::dec_passo_pose(&get_peca(&mut l)?)?;
        if !l.fim(){return None;}Self::nova(id,u,r,t,pref,passo).ok()
    }
}
impl PecaInterrompida{
    pub(crate) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        let mut b=b"V21PCI01".to_vec();b.extend(self.ate.femtossegundos().to_le_bytes());put_peca(&mut b,&self.original.checkpoint(max)?,max)?;Some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],max:usize,max_n:u64)->Option<Self>{
        if d.len()>max{return None;}let mut l=super::ustr_encaminhamento::LeitorSinal::novo(d);if l.ler(8)?!=b"V21PCI01"{return None;}
        let ate=l.instante()?;let p=PecaUniverso::restaurar_checkpoint(&get_peca(&mut l)?,max,max_n)?;
        if !l.fim(){return None;}Self::nova(p,ate).ok()
    }
}
impl PecaFracionaria{
    pub(crate) fn checkpoint(&self,max:usize)->Option<Vec<u8>>{
        let mut b=b"V21PCF01".to_vec();id_peca(&mut b,self.identidade());b.extend(self.limite_fs.to_le_bytes());
        put_peca(&mut b,&self.prefixo.checkpoint(max)?,max)?;
        put_peca(&mut b,&super::upro_pose_curva::cod_passo_angular(&self.passo)?,max)?;Some(b)
    }
    pub(crate) fn restaurar_checkpoint(d:&[u8],max:usize,max_n:u64)->Option<Self>{
        if d.len()>max{return None;}let mut l=super::ustr_encaminhamento::LeitorSinal::novo(d);if l.ler(8)?!=b"V21PCF01"{return None;}
        let(id,u,r,t)=(l.u64()?,l.u64()?,l.u64()?,l.instante()?);
        let limite=u128::from_le_bytes(l.ler(16)?.try_into().ok()?);
        let pref=TrajetoFracionario::restaurar_checkpoint(&get_peca(&mut l)?,max,max_n)?;
        let passo=super::upro_pose_curva::dec_passo_angular(&get_peca(&mut l)?,pref.escala(),max_n)?;
        if !l.fim()||limite>passo.fs{return None;}
        let p=Self::nova(id,u,r,t,pref,passo).ok()?;let fim=p.inicio().ok()?.somar(crate::Duracao::de_femtossegundos(limite))?;
        p.interromper(fim).ok()
    }
}
#[cfg(test)]
mod checkpoint_peca{
    use super::*;
    use super::super::{upro_tateamento::EscalaAngular,upro_geometria::Espessura,upro_crescimento_tempo::FS_PM_BASAL};
    const L:usize=1<<20;
    fn preparar()->(PecaUniverso,PecaInterrompida,PecaFracionaria){
        let e=Espessura::inicial();let esc=EscalaAngular::da_secao(e).unwrap();let q=QuadroCurvo::de_eixos([[1,0,0],[0,1,0],[0,0,1]]).unwrap();let ep=Instante::de_femtossegundos(1u128<<70);
        let t=TrajetoAnalitico::novo(Voxel::novo(-10,20,30),esc,e);
        let a=PecaUniverso::nova(2,1,0,ep,t,PassoPose{quadro:q.clone(),k0:0,k1:0,pm:20}).unwrap();
        let b=PecaUniverso::nova(3,1,0,ep,a.trajeto_ao_fim().unwrap(),PassoPose{quadro:q,k0:0,k1:1,pm:1}).unwrap();
        let cut=b.inicio().unwrap().somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL/3)).unwrap();
        let f=PecaFracionaria::de_inteira(&b).unwrap().interromper(cut).unwrap();let i=PecaInterrompida::nova(b,cut).unwrap();(a,i,f)
    }
    fn continuar(a:PecaUniverso,i:PecaInterrompida,f:PecaFracionaria)->Vec<u8>{
        assert_eq!(i.fim(),f.fim().unwrap());
        let mut b=vec![];
        for t in [a.inicio().unwrap(),a.fim().unwrap(),i.inicio().unwrap(),i.fim(),i.fim().somar(crate::Duracao::de_femtossegundos(FS_PM_BASAL)).unwrap()]{
            for bits in [96,192]{
                for p in [a.certificar(t,bits).unwrap(),i.certificar(t,bits).unwrap(),f.certificar(t,bits).unwrap()]{
                    if let Some(p)=p{b.push(1);let(l,h)=p.limites();for v in [l,h]{for x in [v.x,v.y,v.z]{b.extend(x.to_le_bytes());}}
                    }else{b.push(0);}
                }
            }
        }
        b.extend(a.checkpoint(L).unwrap());b.extend(i.checkpoint(L).unwrap());b.extend(f.checkpoint(L).unwrap());b
    }
    #[test]
    fn s483_checkpoint_peca(){
        let modo=std::env::var("V21_CHECKPOINT_MODO").unwrap_or_default();let pasta=std::env::var_os("V21_CHECKPOINT_DIR").map(std::path::PathBuf::from);
        let da=|x:&[u8]|PecaUniverso::restaurar_checkpoint(x,L,100);
        let di=|x:&[u8]|PecaInterrompida::restaurar_checkpoint(x,L,100);
        let df=|x:&[u8]|PecaFracionaria::restaurar_checkpoint(x,L,100);
        if modo=="retomar"{let p=pasta.unwrap();let a=da(&std::fs::read(p.join("agenda.bin")).unwrap()).unwrap();let i=di(&std::fs::read(p.join("interrompida.bin")).unwrap()).unwrap();let f=df(&std::fs::read(p.join("fracao.bin")).unwrap()).unwrap();
            assert_eq!(continuar(a,i,f),std::fs::read(p.join("continuo.bin")).unwrap());println!("S483 peças retomadas, cortes materiais e poses preservados");return;}
        let(a,i,f)=preparar();let x=a.checkpoint(L).unwrap();let y=i.checkpoint(L).unwrap();let z=f.checkpoint(L).unwrap();
        for j in 0..x.len(){assert!(da(&x[..j]).is_none());}for j in 0..y.len(){assert!(di(&y[..j]).is_none());}for j in 0..z.len(){assert!(df(&z[..j]).is_none());}
        let e=continuar(a,i,f);assert_eq!(continuar(da(&x).unwrap(),di(&y).unwrap(),df(&z).unwrap()),e);
        if modo=="produzir"{let p=pasta.unwrap();std::fs::create_dir_all(&p).unwrap();std::fs::write(p.join("agenda.bin"),x).unwrap();std::fs::write(p.join("interrompida.bin"),y).unwrap();std::fs::write(p.join("fracao.bin"),z).unwrap();std::fs::write(p.join("continuo.bin"),e).unwrap();}
        println!("S483 reta, arco interrompido e peça fracionária preservam expressão e limite realizado");
    }
}
