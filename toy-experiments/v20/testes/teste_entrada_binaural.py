import unittest
from pathlib import Path
import sys
import numpy as np
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "simulacao"))
from entrada_binaural import combinar


class RelogioBinaural(unittest.TestCase):
    def test_defasagem_submilissegundo_preservada(self):
        dados = combinar([([.01], [31], [.2])], [([.01045], [31], [.2])])
        self.assertAlmostEqual((dados.tempo[1] - dados.tempo[0]) * 1000, .45)
        self.assertEqual(dados.lado.tolist(), [0, 1])

    def test_empate_permanece_no_mesmo_instante(self):
        dados = combinar([([.01, .02], [31, 42], [.2, .1])], [([.01], [31], [.4])])
        self.assertEqual(dados.inicios_instantes().tolist(), [0, 2, 3])
        self.assertEqual(set(zip(dados.lado[:2], dados.ponto[:2])), {(0, 31), (1, 31)})
        np.testing.assert_array_equal(dados.magnitude, [.2, .4, .1])

    def test_um_lado_em_silencio_nao_cria_incidencia(self):
        dados = combinar([([], [], []), ([1], [7], [.3])],
                         [([], [], []), ([], [], [])], origem_tempo=2)
        self.assertEqual(list(zip(*dados)), [(3., 0, 1, 7, .3)])
        self.assertEqual(combinar([], []).inicios_instantes().tolist(), [0])

    def test_registro_corrompido_nao_avanca(self):
        with self.assertRaises(ValueError):
            combinar([([.01, .02], [31], [.2, .1])], [([], [], [])])


if __name__ == "__main__":
    unittest.main(verbosity=2)
