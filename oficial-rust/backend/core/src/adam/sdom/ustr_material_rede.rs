//! S104: consulta de material e testemunho de contato na rede de referência.
//! Usa unidades explicitamente incluídas no modelo candidato; sítios de
//! referência/halo nunca passam a ser unidades por aparecerem na semeadura.
//! A consulta usa o índice T26 somente para busca e preserva identidade
//! e indeterminação. Não constitui ligação S64, crescimento ou transporte.
use std::collections::{BTreeMap,BTreeSet};
use crate::{Voxel,espaco::{indice::{IndiceEspacial,ErroIndice},influencia::Caixa}};
use super::{parametros::USTR_CREATION_RADIUS_PM,
    ustr_prolongamentos::{certificar_interior,ErroProlongamento,ProlongamentoCandidato},
    ustr_ocupacao::{classificar_soma,classificar_frusto,OcupacaoCandidata,ErroOcupacao},
    ustr_contato_voxel::{testemunhar,Fronteira,ErroContato,Testemunho}};

/// S108: no estado inicial, célula inteira com centro na interface
/// é propriedade exclusiva de um lado (menor centro espacial). Não há
/// divisão de voxel ou matéria semiaberta. Alternativas são só controle.
pub const USTR_FRONTEIRA_INICIAL:Fronteira=Fronteira::Menor;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroMaterial{
    IdentidadeDuplicada, CentroDuplicado, LimiteEspacial,
    Geometria(ErroProlongamento), Indice(ErroIndice),
    Ocupacao(ErroOcupacao), Contato(ErroContato), RegistroInvalido,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Atribuicao{
    pub unidade:u64,pub soma:bool,pub prolongamentos:Vec<u8>,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ConsultaMaterial{
    pub certos:Vec<Atribuicao>,
    pub indeterminados:Vec<Atribuicao>,
}
impl ConsultaMaterial{
    pub fn unico(&self)->Option<&Atribuicao>{
        if self.certos.len()==1&&self.indeterminados.is_empty(){self.certos.first()}else{None}
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ContatoCandidato{
    pub menor:u64,pub maior:u64,pub prolong_menor:u8,pub prolong_maior:u8,
    pub voxel_menor:Voxel,pub voxel_maior:Voxel,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResultadoContato{
    AusenciaDeUnidade, SemParGeometrico, SemTestemunhoLocal,
    Inconclusivo, Candidato(ContatoCandidato),
}
struct Unidade{centro:Voxel,pontas:Vec<ProlongamentoCandidato>}

pub struct RedeMaterialCandidata{
    unidades:BTreeMap<u64,Unidade>,indice:IndiceEspacial,fronteira:Fronteira,referencia:Vec<Voxel>,
}
impl RedeMaterialCandidata{
    /// Configuração candidata inicial com regra S108 declarada.
    /// Não é regra para concorrência simultânea durante crescimento.
    pub fn nova_inicial(referencia:&[Voxel],unidades:&[(u64,Voxel)],lado:i64,limite:u64)->Result<Self,ErroMaterial>{
        Self::nova(referencia,unidades,lado,limite,USTR_FRONTEIRA_INICIAL)
    }
    pub fn ler_registro_inicial(s:&str,lado:i64,limite:u64)->Result<Self,ErroMaterial>{
        let m=Self::ler_registro(s,lado,limite)?;
        if m.fronteira!=USTR_FRONTEIRA_INICIAL{return Err(ErroMaterial::RegistroInvalido);}
        Ok(m)
    }
    /// Apenas os ids/corpos fornecidos em unidades entram no mapa de material.
    /// Todos os demais centros de referência servem à geometria inicial, não
    /// implicam que uma Ustr correspondente exista ou esteja conectada.
    /// Esta construção é atômica por retorno: não expõe um mapa parcial.
    pub fn nova(referencia:&[Voxel],unidades:&[(u64,Voxel)],lado:i64,limite:u64,fronteira:Fronteira)->Result<Self,ErroMaterial>{
        let mut ref_ordenada=referencia.to_vec();ref_ordenada.sort_by_key(|p|(p.x,p.y,p.z));
        if ref_ordenada.windows(2).any(|v|v[0]==v[1]){return Err(ErroMaterial::CentroDuplicado);}
        let mut idx=IndiceEspacial::novo(lado,limite).map_err(ErroMaterial::Indice)?;
        let mut mapa=BTreeMap::new();let mut vistos=BTreeSet::new();
        for &(id,centro) in unidades{
            if mapa.contains_key(&id){return Err(ErroMaterial::IdentidadeDuplicada);}
            if !vistos.insert((centro.x,centro.y,centro.z)){return Err(ErroMaterial::CentroDuplicado);}
            let pontas=certificar_interior(centro,referencia).map_err(ErroMaterial::Geometria)?;
            let caixa=Caixa::ponto(centro).expandir(USTR_CREATION_RADIUS_PM as u128).map_err(|_|ErroMaterial::LimiteEspacial)?;
            idx.inserir_ou_atualizar(id,caixa).map_err(ErroMaterial::Indice)?;
            mapa.insert(id,Unidade{centro,pontas});
        }
        Ok(Self{unidades:mapa,indice:idx,fronteira,referencia:ref_ordenada})
    }

    /// S105: estado candidato canônico, independente do índice e da ordem
    /// de entrada. Centros reais, políticas, dimensões e eixos/dados dos
    /// prolongamentos são registrados em texto inteiro, sem seed usada para
    /// recuperar a forma. Este formato é inicial/analítico: outro schema
    /// será necessário para deformação temporal e identidade persistente.
    pub fn registro(&self)->String{
        use std::fmt::Write;
        use super::parametros::*;
        let f=match self.fronteira{Fronteira::Vazia=>"V",Fronteira::Menor=>"M",Fronteira::Maior=>"A"};
        let mut r=format!("USTR_REDE_MATERIAL/1\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",f,
            USTR_DIAMETRO_PM,USTR_CREATION_RADIUS_PM,USTR_PONTA_DIST_MIN_S95_PM,
            USTR_PROTUBERANCIA_BASE_DIAM_PM,USTR_PROTUBERANCIA_PONTA_DIAM_PM,USTR_PROTUBERANCIAS_N);
        for p in &self.referencia{writeln!(r,"R\t{}\t{}\t{}",p.x,p.y,p.z).unwrap();}
        for (&id,u) in &self.unidades{
            let p=u.centro;writeln!(r,"U\t{}\t{}\t{}\t{}",id,p.x,p.y,p.z).unwrap();
            for(i,t)in u.pontas.iter().enumerate(){
                let v=t.vizinho;let q=t.centro_disco_duplo;let n=t.normal;
                writeln!(r,"P\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",id,i,v.x,v.y,v.z,q[0],q[1],q[2],n[0],n[1],n[2]).unwrap();
            }
        }
        r
    }
    /// Recupera centros do registro (SEM sortear). Reconstitui a geometria
    /// da versão inicial para VALIDAR todos os campos persistidos; o texto
    /// deve ser exatamente canônico. Não restaura ligações ou cronologia.
    /// Um registro de geometria deformada NÃO pode ser aceito por este leitor.
    pub fn ler_registro(s:&str,lado:i64,limite:u64)->Result<Self,ErroMaterial>{
        fn num<T:std::str::FromStr>(s:&str)->Result<T,ErroMaterial>{s.parse().map_err(|_|ErroMaterial::RegistroInvalido)}
        let mut l=s.lines();let h:Vec<_>=l.next().ok_or(ErroMaterial::RegistroInvalido)?.split('\t').collect();
        if h.len()!=8||h[0]!="USTR_REDE_MATERIAL/1"{return Err(ErroMaterial::RegistroInvalido);}
        let f=match h[1]{"V"=>Fronteira::Vazia,"M"=>Fronteira::Menor,"A"=>Fronteira::Maior,_=>return Err(ErroMaterial::RegistroInvalido)};
        let mut refs=Vec::new();let mut us=Vec::new();
        for linha in l{
            let x:Vec<_>=linha.split('\t').collect();
            match x.first().copied(){
                Some("R") if x.len()==4=>refs.push(Voxel::novo(num(x[1])?,num(x[2])?,num(x[3])?)),
                Some("U") if x.len()==5=>us.push((num(x[1])?,Voxel::novo(num(x[2])?,num(x[3])?,num(x[4])?))),
                Some("P") if x.len()==12=>{}, // verificação integral por igualdade canônica abaixo
                _=>return Err(ErroMaterial::RegistroInvalido),
            }
        }
        let r=Self::nova(&refs,&us,lado,limite,f)?;
        if r.registro()!=s{return Err(ErroMaterial::RegistroInvalido);}
        Ok(r)
    }

    fn avaliar(&self,p:Voxel,ids:impl IntoIterator<Item=u64>)->Result<ConsultaMaterial,ErroMaterial>{
        use OcupacaoCandidata::*;
        let mut r=ConsultaMaterial{certos:Vec::new(),indeterminados:Vec::new()};
        for id in ids{
            let u=&self.unidades[&id];
            let mut c=Atribuicao{unidade:id,soma:classificar_soma(u.centro,p)==Dentro,prolongamentos:Vec::new()};
            let mut inc=Atribuicao{unidade:id,soma:false,prolongamentos:Vec::new()};
            for (i,t) in u.pontas.iter().enumerate(){
                match classificar_frusto(u.centro,t.vizinho,p,self.fronteira).map_err(ErroMaterial::Ocupacao)?{
                    Dentro=>c.prolongamentos.push(i as u8),
                    Indeterminado=>inc.prolongamentos.push(i as u8),
                    Fora=>{},
                }
            }
            if c.soma||!c.prolongamentos.is_empty(){r.certos.push(c);}
            if !inc.prolongamentos.is_empty(){r.indeterminados.push(inc);}
        }
        Ok(r)
    }

    /// S111: avaliar demanda apenas contra o conjunto participante do mapa,
    /// nunca contra sítios nominais ou centros de halo. Evidências de cobertura
    /// e expansão continuam explícitas; não inferir de mera distância.
    pub fn avaliar_demanda(&self,p:Option<Voxel>,ev:&[super::ustr_lacuna::EvidenciaLocal])->Result<super::ustr_lacuna::Avaliacao,super::ustr_lacuna::ErroLacuna>{
        let centros:Vec<_>=self.unidades.iter().map(|(&id,u)|super::ustr_lacuna::UstrPresente{id,centro:u.centro}).collect();
        super::ustr_lacuna::avaliar(p,&centros,ev)
    }

    pub fn consultar(&self,p:Voxel)->Result<ConsultaMaterial,ErroMaterial>{
        self.avaliar(p,self.indice.consultar(Caixa::ponto(p)).map_err(ErroMaterial::Indice)?)
    }
    /// Exaustivo de referência, não uma alternativa de otimização.
    pub fn consultar_exaustivo(&self,p:Voxel)->Result<ConsultaMaterial,ErroMaterial>{
        self.avaliar(p,self.unidades.keys().copied())
    }
    /// Para um testemunho, ambas as Ustrs precisam existir neste mapa,
    /// possuir pontas recíprocas e seus respectivos voxels devem ter
    /// ocupação exclusiva e identidade de prolongamento confirmadas.
    /// Não autoriza registrar enlace nem iniciar transporte.
    pub fn contato_candidato(&self,a:u64,b:u64)->Result<ResultadoContato,ErroMaterial>{
        use ResultadoContato::*;
        let (Some(ua),Some(ub))=(self.unidades.get(&a),self.unidades.get(&b)) else{return Ok(AusenciaDeUnidade);};
        let Some(ia)=ua.pontas.iter().position(|t|t.vizinho==ub.centro)else{return Ok(SemParGeometrico);};
        let Some(ib)=ub.pontas.iter().position(|t|t.vizinho==ua.centro)else{return Ok(SemParGeometrico);};
        let Some(Testemunho{menor,maior})=testemunhar(ua.centro,ub.centro,self.fronteira).map_err(ErroMaterial::Contato)?.primeiro
        else{return Ok(SemTestemunhoLocal);};
        let ordem=(ua.centro.x,ua.centro.y,ua.centro.z)<(ub.centro.x,ub.centro.y,ub.centro.z);
        let (m,M,im,iM)=if ordem{(a,b,ia,ib)}else{(b,a,ib,ia)};
        let rm=self.consultar(menor)?;let rM=self.consultar(maior)?;
        let (Some(x),Some(y))=(rm.unico(),rM.unico())else{return Ok(Inconclusivo);};
        if x.unidade!=m||y.unidade!=M||!x.prolongamentos.contains(&(im as u8))||!y.prolongamentos.contains(&(iM as u8)){
            return Ok(Inconclusivo);
        }
        Ok(Candidato(ContatoCandidato{menor:m,maior:M,prolong_menor:im as u8,prolong_maior:iM as u8,voxel_menor:menor,voxel_maior:maior}))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use super::super::ustr_semeadura::semear;
    use std::fmt::Write;
    #[test]
    fn material_e_contatos_na_rede_candidata(){
        let mut trace=String::from("USTR_REDE_MATERIAL_REF/1\n");
        let(mut consultas,mut contatos,mut sem_par,mut inconclusivos)=(0,0,0,0);
        for seed in [0,1,1701,1702,u64::MAX]{
            let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let refcs:Vec<_>=pts.iter().map(|p|p.centro).collect();
            let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
            assert_eq!(us.len(),54);
            for f in [Fronteira::Vazia,Fronteira::Menor,Fronteira::Maior]{
                let rede=RedeMaterialCandidata::nova(&refcs,&us,10_000_000,1000,f).unwrap();
                let mut rev=us.clone();rev.reverse();
                let outra=RedeMaterialCandidata::nova(&refcs,&rev,25_000_000,1000,f).unwrap();
                writeln!(trace,"seed\t{}\t{:?}",seed,f).unwrap();
                for &(id,c) in &us{
                    let q=rede.consultar(c).unwrap();assert_eq!(q,rede.consultar_exaustivo(c).unwrap());assert_eq!(q,outra.consultar(c).unwrap());consultas+=1;
                    assert_eq!(q.unico().unwrap().unidade,id);assert!(q.unico().unwrap().soma);
                    assert_eq!(rede.contato_candidato(id,999999).unwrap(),ResultadoContato::AusenciaDeUnidade);
                }
                for (i,&(a,_)) in us.iter().enumerate(){for &(b,_) in &us[i+1..]{
                    let r=rede.contato_candidato(a,b).unwrap();
                    assert_eq!(r,outra.contato_candidato(b,a).unwrap());
                    match r{
                        ResultadoContato::Candidato(w)=>{
                            for p in [w.voxel_menor,w.voxel_maior]{
                                assert_eq!(rede.consultar(p).unwrap(),rede.consultar_exaustivo(p).unwrap());
                                assert_eq!(rede.consultar(p).unwrap(),outra.consultar(p).unwrap());consultas+=1;
                            }
                            let x=w.voxel_menor;let y=w.voxel_maior;
                            writeln!(trace,"P\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",w.menor,w.maior,w.prolong_menor,w.prolong_maior,x.x,x.y,x.z,y.x,y.y,y.z).unwrap();contatos+=1;
                        }
                        ResultadoContato::SemParGeometrico=>sem_par+=1,
                        _=>inconclusivos+=1,
                    }
                }}
            }
        }
        writeln!(trace,"RES\t{}\t{}\t{}\t{}",consultas,contatos,sem_par,inconclusivos).unwrap();
        if let Ok(path)=std::env::var("USTR_REDE_MATERIAL_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S104 consultas={} contatos={} sem_par={} inconclusivos={}",consultas,contatos,sem_par,inconclusivos);
        assert_eq!(contatos+sem_par+inconclusivos,15*54*53/2);
    }

    #[test]
    fn registro_canonico_restaura_sem_ressorteio(){
        let mut trace=String::new();
        for seed in [0,1701,u64::MAX]{
            // Maior que os inteiros exatos de Number JS.
            let pts=semear(Voxel::novo(9_007_199_254_740_993,-9_007_199_254_740_993,101),[-2,-2,-2],[3,3,3],seed,250).unwrap();
            let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
            let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|((1u64<<53)+1+i as u64,s.centro)).collect();
            for f in [Fronteira::Vazia,Fronteira::Menor,Fronteira::Maior]{
                let m=RedeMaterialCandidata::nova(&refs,&us,10_000_000,1000,f).unwrap();
                let r=m.registro();
                let mut rev=refs.clone();rev.reverse();let mut ur=us.clone();ur.reverse();
                let m2=RedeMaterialCandidata::nova(&rev,&ur,25_000_000,1000,f).unwrap();
                assert_eq!(r,m2.registro());
                let l=RedeMaterialCandidata::ler_registro(&r,25_000_000,1000).unwrap();
                assert_eq!(r,l.registro());
                for &(id,p) in &us{
                    assert_eq!(l.consultar(p).unwrap(),m.consultar(p).unwrap());
                    for &(other,_) in us.iter().take(4){assert_eq!(m.contato_candidato(id,other).unwrap(),l.contato_candidato(id,other).unwrap());}
                }
                let mut linhas:Vec<_>=r.lines().map(str::to_owned).collect();
                let p=linhas.iter().position(|x|x.starts_with("P\t")).unwrap();
                linhas[p].push('0');
                assert!(matches!(RedeMaterialCandidata::ler_registro(&(linhas.join("\n")+"\n"),25_000_000,1000),Err(ErroMaterial::RegistroInvalido)));
                assert!(matches!(RedeMaterialCandidata::ler_registro(&r.replace("USTR_REDE_MATERIAL/1","USTR_REDE_MATERIAL/2"),25_000_000,1000),Err(ErroMaterial::RegistroInvalido)));
                writeln!(trace,"seed\t{}\t{:?}",seed,f).unwrap();trace.push_str(&r);
            }
        }
        if let Ok(path)=std::env::var("USTR_REDE_REGISTRO_TRACE"){std::fs::write(path,trace).unwrap();}
        println!("S105 registros=9 unidades=486 prolongamentos=6804");
    }


    #[test]
    fn s108_voxel_inteiro_dono_unico_na_inicializacao(){
        let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],1701,250).unwrap();
        let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
        let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
        let m=RedeMaterialCandidata::nova_inicial(&refs,&us,25_000_000,1000).unwrap();
        let control=RedeMaterialCandidata::nova(&refs,&us,25_000_000,1000,Fronteira::Menor).unwrap();
        assert_eq!(m.registro(),control.registro());
        assert_eq!(m.registro(),RedeMaterialCandidata::ler_registro_inicial(&m.registro(),10_000_000,1000).unwrap().registro());
        for alternativa in [Fronteira::Vazia,Fronteira::Maior]{
            let m2=RedeMaterialCandidata::nova(&refs,&us,25_000_000,1000,alternativa).unwrap();
            assert!(matches!(RedeMaterialCandidata::ler_registro_inicial(&m2.registro(),25_000_000,1000),Err(ErroMaterial::RegistroInvalido)));
        }
        let a=Voxel::novo(0,0,0);let b=Voxel::novo(42_000_000,0,0);let meio=Voxel::novo(21_000_000,0,0);
        assert_eq!(classificar_frusto(a,b,meio,USTR_FRONTEIRA_INICIAL),Ok(OcupacaoCandidata::Dentro));
        assert_eq!(classificar_frusto(b,a,meio,USTR_FRONTEIRA_INICIAL),Ok(OcupacaoCandidata::Fora));
        let viz=Voxel::novo(21_000_001,0,0);
        assert_eq!(classificar_frusto(b,a,viz,USTR_FRONTEIRA_INICIAL),Ok(OcupacaoCandidata::Dentro));
        assert_eq!(classificar_frusto(a,b,viz,USTR_FRONTEIRA_INICIAL),Ok(OcupacaoCandidata::Fora));
        println!("S108 voxel_inteiro_dono_unico contato_face_adjacente");
    }


    #[test]
    fn s111_halo_nao_atende_demanda(){
        use super::super::ustr_lacuna::{Avaliacao,EvidenciaLocal,EstadoLocal};
        let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],1701,250).unwrap();
        let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
        let a=pts.iter().find(|p|p.nominal==Voxel::novo(0,0,0)).unwrap().centro;
        let q=Voxel::novo(21_000_000,21_000_000,21_000_000);
        let b=pts.iter().find(|p|p.nominal==q).unwrap().centro;
        let um=RedeMaterialCandidata::nova_inicial(&refs,&[(1,a)],25_000_000,1000).unwrap();
        assert_eq!(um.avaliar_demanda(Some(q),&[]),Ok(Avaliacao::LacunaRadial));
        let dois=RedeMaterialCandidata::nova_inicial(&refs,&[(1,a),(2,b)],25_000_000,1000).unwrap();
        assert_eq!(dois.avaliar_demanda(Some(q),&[]),Ok(Avaliacao::InvestigarSuporte));
        assert_eq!(dois.avaliar_demanda(Some(q),&[EvidenciaLocal{id:2,estado:EstadoLocal::ApoioEfetivo}]),Ok(Avaliacao::ApoioExistente));
    }

    #[test]
    fn cadastro_material_nao_inventa_unidade(){
        let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],1,250).unwrap();
        let refcs:Vec<_>=pts.iter().map(|p|p.centro).collect();
        let c=pts.iter().find(|p|p.sitio.x==0&&p.sitio.y==0&&p.sitio.z==0&&!p.sitio.corpo).unwrap().centro;
        let vazio=RedeMaterialCandidata::nova(&refcs,&[],25_000_000,1000,Fronteira::Menor).unwrap();
        assert!(vazio.consultar(c).unwrap().certos.is_empty());
        let um=RedeMaterialCandidata::nova(&refcs,&[(7,c)],25_000_000,1000,Fronteira::Menor).unwrap();
        assert_eq!(um.consultar(c).unwrap().unico().unwrap().unidade,7);
        assert_eq!(um.contato_candidato(7,8).unwrap(),ResultadoContato::AusenciaDeUnidade);
        assert!(matches!(RedeMaterialCandidata::nova(&refcs,&[(7,c),(8,c)],25_000_000,1000,Fronteira::Menor),Err(ErroMaterial::CentroDuplicado)));
        assert!(matches!(RedeMaterialCandidata::nova(&refcs,&[(7,c)],1,1,Fronteira::Menor),Err(ErroMaterial::Indice(_))));
    }
}
