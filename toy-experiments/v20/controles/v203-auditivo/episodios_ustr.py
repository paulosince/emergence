"""Busca local de sensores e episódios sem varrer todas as Ustrs a cada passo.

Mantém a função de campo compacta da bancada antiga. A saída é somente a
observação local e o fechamento de episódios; o chamador decide a ação física.
"""
from dataclasses import dataclass
import numpy as np
from scipy.spatial import cKDTree


@dataclass(frozen=True)
class Fechamento:
    corpo: int
    ponta: int
    houve_resposta: bool


class EpisodiosUstr:
    def __init__(self, corpos, eixos, *, offset, raio, limiar_glut, limiar_its,
                 raio_contato, campo):
        self._corpos = [*np.asarray(corpos, dtype=float)]
        self._pendentes = np.empty((0, 3))
        self._indice = cKDTree(self._corpos)
        self._base = len(corpos)
        self._eixos = np.asarray(eixos, dtype=float)
        self._offset = offset
        self._raio = raio
        self._limiar_glut = limiar_glut
        self._limiar_its = limiar_its
        self._raio_contato = raio_contato
        self._campo = campo
        self._abertos = {}
        self.sensores_ultimo_passo = 0

    def adicionar(self, centro):
        self._corpos.append(np.asarray(centro, dtype=float))
        self._pendentes = np.vstack((self._pendentes, centro))
        if len(self._pendentes) >= 512:
            self._indice = cKDTree(self._corpos)
            self._base = len(self._corpos)
            self._pendentes = np.empty((0, 3))

    def _locais(self, origens, raio):
        if not len(origens):
            return np.empty(0, dtype=np.intp)
        encontrados = self._indice.query_ball_point(origens, raio)
        partes = [np.concatenate(encontrados).astype(np.intp, copy=False)]
        if len(self._pendentes):
            extras = cKDTree(self._pendentes).query_ball_point(origens, raio)
            partes.append(np.concatenate(extras).astype(np.intp, copy=False) + self._base)
        return np.unique(np.concatenate(partes))

    def ocupado(self, centro, raio):
        if self._indice.query(centro, distance_upper_bound=raio)[0] < raio:
            return True
        return bool(len(self._pendentes) and
                    np.any(np.linalg.norm(self._pendentes-centro, axis=1) < raio))

    def passo(self, t, glut, its, pontos_uint, uint_hot):
        # ITS não inicia um episódio sozinho. Incluir abertos é indispensável:
        # a expiração do glutamato deve fechar o episódio no primeiro passo frio.
        procurados = np.concatenate([p for _,p,_ in glut]) if glut else np.empty((0,3))
        locais = self._locais(procurados, self._raio+self._offset)
        if self._abertos:
            locais = np.union1d(locais, np.fromiter((i for i,_ in self._abertos), dtype=np.intp))
        largura=len(self._eixos)
        self.sensores_ultimo_passo=len(locais)*largura
        if not len(locais):
            return []
        centros=np.array([self._corpos[i] for i in locais])
        pontas=(centros[:,None,:] + self._offset*self._eixos).reshape(-1,3)
        ativo=self._campo(pontas,glut,t)>=self._limiar_glut
        resposta=self._campo(pontas,its,t)>=self._limiar_its
        hot=np.asarray(uint_hot,dtype=bool).ravel()
        if hot.any():
            contatos=cKDTree(np.asarray(pontos_uint)[hot]).query(pontas)[0]
            resposta |= contatos <= self._raio_contato
        respostas=resposta.reshape(-1,largura)
        ligados=ativo.reshape(-1,largura)
        fech=[]
        for linha,corpo in enumerate(locais):
            for ponta in range(largura):
                chave=(int(corpo),ponta)
                ouvindo=bool(respostas[linha,ponta])
                if ligados[linha,ponta]:
                    self._abertos[chave] = self._abertos.get(chave,False) or ouvindo
                elif chave in self._abertos:
                    fech.append(Fechamento(*chave,self._abertos.pop(chave) or ouvindo))
        return fech
