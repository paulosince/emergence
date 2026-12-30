//! S106: registro explícito de enlaces no modelo estático candidato.
//! A consulta de geometria/material não cria enlace. Uma operação distinta
//! deve verificar as duas unidades e um testemunho material exclusivo.
//! Sem transporte, plasticidade, alteração geométrica ou efeito no motor.
use std::collections::{BTreeMap,BTreeSet};
use crate::Instante;
use super::ustr_material_rede::{RedeMaterialCandidata,ResultadoContato,ContatoCandidato,ErroMaterial};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EnlaceCandidato{
    pub contato:ContatoCandidato,
    pub constituido:Instante,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Constituicao{
    Criado(EnlaceCandidato),JaExistia(EnlaceCandidato),Recusado(ResultadoContato),
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ErroEnlace{ForaDeOrdem,Material(ErroMaterial),RegistroInvalido}
/// Empresta imutavelmente o modelo candidato: um registro não pode
/// sobreviver silenciosamente à mudança de geometria de origem. O futuro
/// motor dinâmico deve constituir/desconstituir em eventos causais próprios.
pub struct EnlacesCandidatos<'a>{
    modelo:&'a RedeMaterialCandidata,
    enlaces:BTreeMap<(u64,u64),EnlaceCandidato>,
    adj:BTreeMap<u64,BTreeSet<u64>>,
    ultimo:Option<Instante>,
}
impl<'a> EnlacesCandidatos<'a>{
    pub fn novo(modelo:&'a RedeMaterialCandidata)->Self{
        Self{modelo,enlaces:BTreeMap::new(),adj:BTreeMap::new(),ultimo:None}
    }
    pub fn constituir(&mut self,a:u64,b:u64,agora:Instante)->Result<Constituicao,ErroEnlace>{
        if self.ultimo.is_some_and(|t|agora<t){return Err(ErroEnlace::ForaDeOrdem);}
        // A ordem espacial do testemunho não se confunde com a chave do par.
        let chave=(a.min(b),a.max(b));
        if let Some(e)=self.enlaces.get(&chave).copied(){
            self.ultimo=Some(agora);
            return Ok(Constituicao::JaExistia(e));
        }
        match self.modelo.contato_candidato(a,b).map_err(ErroEnlace::Material)?{
            ResultadoContato::Candidato(w)=>{
                let e=EnlaceCandidato{contato:w,constituido:agora};
                self.enlaces.insert(chave,e);
                self.adj.entry(a).or_default().insert(b);
                self.adj.entry(b).or_default().insert(a);
                self.ultimo=Some(agora);
                Ok(Constituicao::Criado(e))
            },
            r=>{
                self.ultimo=Some(agora);
                Ok(Constituicao::Recusado(r))
            }
        }
    }

    /// S107: persistência separada dos registros de enlace. Não é
    /// suficiente ter material adjacente: só enlaces explicitamente
    /// constituídos são serializados. Preserva instante e testemunho.
    pub fn registro(&self)->String{
        use std::fmt::Write;
        let t=self.ultimo.map_or("-".to_string(),|t|t.femtossegundos().to_string());
        let mut s=format!("USTR_ENLACES_CANDIDATOS/1\t{}\n",t);
        for (&(a,b),e) in &self.enlaces{
            let c=e.contato;let x=c.voxel_menor;let y=c.voxel_maior;
            writeln!(s,"E\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",a,b,e.constituido.femtossegundos(),
                c.menor,c.maior,c.prolong_menor,c.prolong_maior,x.x,x.y,x.z,y.x,y.y,y.z).unwrap();
        }
        s
    }
    /// Recupera somente o conjunto de enlaces registrado. Verifica
    /// testemunhos contra o MESMO modelo material de referência, sem
    /// inferir enlace dos demais pares, nem reexecutar sinais. Os instantes
    /// vêm do registro; restauração não os substitui pelo instante atual.
    pub fn ler_registro(modelo:&'a RedeMaterialCandidata,s:&str)->Result<Self,ErroEnlace>{
        fn num<T:std::str::FromStr>(s:&str)->Result<T,ErroEnlace>{s.parse().map_err(|_|ErroEnlace::RegistroInvalido)}
        let mut linhas=s.lines();let h:Vec<_>=linhas.next().ok_or(ErroEnlace::RegistroInvalido)?.split('\t').collect();
        if h.len()!=2||h[0]!="USTR_ENLACES_CANDIDATOS/1"{return Err(ErroEnlace::RegistroInvalido);}
        let ultimo=if h[1]=="-"{None}else{Some(Instante::de_femtossegundos(num(h[1])?))};
        let mut e=Self::novo(modelo);
        for linha in linhas{
            let f:Vec<_>=linha.split('\t').collect();
            if f.len()!=14||f[0]!="E"{return Err(ErroEnlace::RegistroInvalido);}
            let a:u64=num(f[1])?;let b:u64=num(f[2])?;let t=Instante::de_femtossegundos(num(f[3])?);
            if a>=b||e.enlaces.contains_key(&(a,b))||ultimo.is_none_or(|u|t>u){return Err(ErroEnlace::RegistroInvalido);}
            let ResultadoContato::Candidato(w)=modelo.contato_candidato(a,b).map_err(ErroEnlace::Material)? else{return Err(ErroEnlace::RegistroInvalido);};
            e.enlaces.insert((a,b),EnlaceCandidato{contato:w,constituido:t});
            e.adj.entry(a).or_default().insert(b);e.adj.entry(b).or_default().insert(a);
        }
        e.ultimo=ultimo;
        if e.registro()!=s{return Err(ErroEnlace::RegistroInvalido);}
        Ok(e)
    }

    pub fn vizinhos(&self,id:u64)->impl Iterator<Item=u64>+'_{
        self.adj.get(&id).into_iter().flat_map(|x|x.iter().copied())
    }
    pub fn registros(&self)->impl Iterator<Item=&EnlaceCandidato>{self.enlaces.values()}
    pub fn quantidade(&self)->usize{self.enlaces.len()}
    pub fn enlace(&self,a:u64,b:u64)->Option<&EnlaceCandidato>{self.enlaces.get(&(a.min(b),a.max(b)))}
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{ustr_semeadura::semear,ustr_contato_voxel::Fronteira};
    use crate::Voxel;

    #[test]
    fn restaura_apenas_enlaces_registrados_e_preserva_tempos(){
        let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],1701,250).unwrap();
        let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
        let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
        for f in [Fronteira::Vazia,Fronteira::Menor,Fronteira::Maior]{
            let m=RedeMaterialCandidata::nova(&refs,&us,25_000_000,1000,f).unwrap();
            let mut e=EnlacesCandidatos::novo(&m);
            let t=Instante::de_femtossegundos((1u128<<64)+1);
            let later=Instante::de_femtossegundos(t.femtossegundos()+1);
            let mut encontrados=Vec::new();
            for(i,&(a,_))in us.iter().enumerate(){for &(b,_) in &us[i+1..]{
                if let ResultadoContato::Candidato(_)=m.contato_candidato(a,b).unwrap(){encontrados.push((a,b));}
            }}
            for &(a,b) in encontrados.iter().take(3){assert!(matches!(e.constituir(a,b,t),Ok(Constituicao::Criado(_))));}
            assert_eq!(e.constituir(us[0].0,999999,later),Ok(Constituicao::Recusado(ResultadoContato::AusenciaDeUnidade)));
            let s=e.registro();let mut x=EnlacesCandidatos::ler_registro(&m,&s).unwrap();
            assert_eq!(s,x.registro());assert_eq!(x.quantidade(),3);
            for (i,&(a,b)) in encontrados.iter().enumerate(){
                if i<3{assert_eq!(x.enlace(a,b).unwrap().constituido,t);}
                else{assert!(x.enlace(a,b).is_none());}
            }
            assert_eq!(x.constituir(encontrados[0].0,encontrados[0].1,t),Err(ErroEnlace::ForaDeOrdem));
            let mut linhas:Vec<_>=s.lines().map(str::to_owned).collect();linhas[1].push('0');
            assert!(matches!(EnlacesCandidatos::ler_registro(&m,&(linhas.join("\n")+"\n")),Err(ErroEnlace::RegistroInvalido)));
        }
        println!("S107 registros=3 enlaces=9 excedentes_nao_constituidos");
    }

    #[test]
    fn registro_explicitamente_constituido_e_sem_vizinho_inventado(){
        let pts=semear(Voxel::novo(0,0,0),[-2,-2,-2],[3,3,3],1701,250).unwrap();
        let refs:Vec<_>=pts.iter().map(|p|p.centro).collect();
        let us:Vec<_>=pts.iter().enumerate().filter(|(_,s)|[s.sitio.x,s.sitio.y,s.sitio.z].into_iter().all(|i|(-1..2).contains(&i))).map(|(i,s)|(i as u64,s.centro)).collect();
        for f in [Fronteira::Vazia,Fronteira::Menor,Fronteira::Maior]{
            let m=RedeMaterialCandidata::nova(&refs,&us,25_000_000,1000,f).unwrap();
            let mut e=EnlacesCandidatos::novo(&m);
            let t=Instante::de_femtossegundos(0);
            let later=Instante::de_femtossegundos(1);
            assert_eq!(e.quantidade(),0);
            let mut esperado=BTreeMap::<u64,BTreeSet<u64>>::new();let(mut feitos,mut recusados)=(0,0);
            for(i,&(a,_))in us.iter().enumerate(){for &(b,_)in &us[i+1..]{
                let w=m.contato_candidato(a,b).unwrap();
                assert!(e.enlace(a,b).is_none()); // consulta nunca registra.
                match e.constituir(a,b,t).unwrap(){
                    Constituicao::Criado(x)=>{
                        assert_eq!(w,ResultadoContato::Candidato(x.contato));assert_eq!(x.constituido,t);
                        esperado.entry(a).or_default().insert(b);esperado.entry(b).or_default().insert(a);feitos+=1;
                        assert_eq!(e.constituir(b,a,t),Ok(Constituicao::JaExistia(x)));
                    },
                    Constituicao::Recusado(x)=>{assert_eq!(w,x);recusados+=1;assert!(e.enlace(a,b).is_none());},
                    Constituicao::JaExistia(_)=>panic!("par duplicado"),
                }
            }}
            assert_eq!(e.quantidade(),feitos);assert_eq!(feitos+recusados,54*53/2);
            for (a,_) in &us{
                assert_eq!(e.vizinhos(*a).collect::<BTreeSet<_>>(),esperado.remove(a).unwrap_or_default());
            }
            assert_eq!(e.constituir(us[0].0,999999,later),Ok(Constituicao::Recusado(ResultadoContato::AusenciaDeUnidade)));
            assert_eq!(e.constituir(us[0].0,us[1].0,t),Err(ErroEnlace::ForaDeOrdem));
            assert_eq!(e.quantidade(),feitos);
            println!("S106 politica={:?} enlaces={} recusados={}",f,feitos,recusados);
        }
    }
}
