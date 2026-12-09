import unittest
import numpy as np
from rodar import simulate, PONTOS, C, CHUNK_FRAMES, GROWTH

class InstrumentalGrowth(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.principal=simulate()
        cls.rect=simulate(gire=False)
        cls.no_spine=simulate(extension=False)
        cls.no_its=simulate(its_enabled=False)

    def test_discrete_chunks_and_local_steering(self):
        for actual,control in zip(self.principal['paths'],self.rect['paths']):
            steps=np.asarray(actual['steps'])
            self.assertTrue(np.allclose(steps[:,1]-steps[:,0],C.passo))
            self.assertTrue(np.array_equal(steps[:-1,5:8],steps[1:,2:5]))
            self.assertTrue(np.allclose(np.diff(steps[:,1]),CHUNK_FRAMES*C.passo))
            self.assertTrue(np.allclose(np.linalg.norm(steps[:,5:8]-steps[:,2:5],axis=1),GROWTH*CHUNK_FRAMES*C.passo))
            self.assertGreater(steps[-1,1],33)
            self.assertGreater(actual['max_turn_deg'],10)
            self.assertLess(control['max_turn_deg'],1e-5)

    def test_glutamate_reaches_uint_before_its(self):
        g=np.asarray(self.principal['releases'])
        for its in self.principal['its_releases']:
            t=np.array(its[0]);q=np.asarray(its[1:4])
            causal=(g[:,0]<t)&(t-g[:,0]<C.expiracao_sinal)&(np.linalg.norm(g[:,1:4]-q,axis=1)<C.glut)
            self.assertTrue(causal.any())
        for evt in self.principal['audit']:
            if evt['type']=='Upro marcada':
                own=[g['t_ms'] for g in self.principal['audit'] if g['type']=='ponta livre libera glutamato' and g['path']==evt['path'] and g['t_ms']<evt['t_ms']]
                self.assertTrue(own)
        self.assertFalse(self.no_its['its_releases'])

    def test_extension_is_actual_motion_from_a_receptor(self):
        self.assertTrue(self.principal['extensions'])
        self.assertEqual(self.no_spine['extensions'],[])
        for e in self.principal['extensions']:
            p=np.asarray(e['points'])
            self.assertGreater(e['length_mm'],0)
            self.assertTrue(np.array_equal(p[0,1:],PONTOS[e['receptor']]))
            self.assertAlmostEqual(np.linalg.norm(p[-1,1:]-p[0,1:]),e['length_mm'])

    def test_do_not_fabricate_connection(self):
        self.assertNotIn('aceite local',self.principal['summary'])
        hits=[x for x in self.principal['audit'] if x['type']=='contato local']
        self.assertTrue(hits)
        self.assertTrue(all(not x['accepted'] for x in hits))
        self.assertNotIn('aceite local',self.rect['summary'])

if __name__=='__main__':
    unittest.main()
