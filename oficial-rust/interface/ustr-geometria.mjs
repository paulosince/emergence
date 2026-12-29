// Adapter somente leitura: recebe a geometria realizada pelo backend.
// As conversões para Number destinam-se exclusivamente ao desenho.
function inteiroDecimal(x) {
  if (typeof x !== "string" || !/^(0|-?[1-9][0-9]*)$/.test(x)) throw new Error("inteiro decimal inválido");
  return BigInt(x);
}
function ponto(x) {
  if (!Array.isArray(x) || x.length !== 3) throw new Error("ponto inválido");
  return x.map(inteiroDecimal);
}
const limite = BigInt(Number.MAX_SAFE_INTEGER);
function micrometros(v) {
  if (v > limite || v < -limite) throw new Error("rebase a origem visual antes da conversão");
  return Number(v) / 1_000_000;
}
function relativo(a, b) { return a.map((p, k) => micrometros(p - b[k])); }

export function lerGeometriaUstr(record, origemVisualPm) {
  if (record?.schema !== "ustr-geometria/1" || !Array.isArray(record.protuberancias)) throw new Error("schema Ustr incompatível");
  if (!Array.isArray(origemVisualPm) || origemVisualPm.length !== 3 || origemVisualPm.some(v => typeof v !== "bigint")) throw new Error("origem visual deve estar em pm BigInt");
  const id = inteiroDecimal(record.ustr_id);
  const centroPm = ponto(record.centro_pm);
  const centroUm = relativo(centroPm, origemVisualPm);
  const somaDiamPm = inteiroDecimal(record.soma_diam_pm);
  const territorioDiamPm = inteiroDecimal(record.territorio_diam_pm);
  const somaRaio = micrometros(somaDiamPm) / 2;
  const territorioRaio = micrometros(territorioDiamPm) / 2;
  const ids = new Set();
  const protuberancias = record.protuberancias.map(p => {
    const pid = inteiroDecimal(p.id);
    if (ids.has(pid)) throw new Error("identidade duplicada");
    ids.add(pid);
    const pontaPm = ponto(p.ponta_pm);
    const pontaUm = relativo(pontaPm, origemVisualPm);
    const eixo = relativo(pontaPm, centroPm);
    const comprimento = Math.hypot(...eixo);
    const baseRaio = micrometros(inteiroDecimal(p.base_diam_pm)) / 2;
    const pontaRaio = micrometros(inteiroDecimal(p.ponta_diam_pm)) / 2;
    if (!(comprimento > somaRaio && baseRaio > 0 && baseRaio < somaRaio && pontaRaio > 0 && pontaRaio <= baseRaio)) throw new Error("geometria incompatível");
    // Disco da base contido no soma; matemática só do renderer.
    const inicioRadial = Math.sqrt(somaRaio*somaRaio - baseRaio*baseRaio);
    const baseUm = centroUm.map((q, k) => q + eixo[k] / comprimento * inicioRadial);
    return { id:pid, pontaPm, pontaUm, baseUm, baseRaioUm:baseRaio, pontaRaioUm:pontaRaio };
  });
  return { id, centroPm, centroUm, somaRaioUm:somaRaio, territorioRaioUm:territorioRaio, protuberancias };
}
