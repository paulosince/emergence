# Replay compacto das Upros

`compactar-upros.py` é uma etapa de apresentação, depois de validar os
UPROs esquerdo e direito. Não participa da PCRT nem muda o arquivo bruto.
Agrupa toda Upro nascida por (lado, faixa, ponto), inclusive as que não
passaram. Conserva nascimento, ponta final e classificação de saída.
Descarta amostras intermediárias só do replay, com tolerância declarada
para a interpolação de posição no mesmo instante; o arquivo científico
não perde nenhuma amostra. UVIS registra coordenadas e tempos como
Float32 (o UPRO original usa Float64). A forma de agrupar na cena não
transforma dois pontos de uma faixa em Cpros diferentes.

Cada bloco, gzip e little endian, cobre 8 das 64 faixas de um lado.
Cabeçalho: `UVIS`, versão, lado e número de Upros (12 bytes numéricos).
Cada Upro: faixa e ponto (uint16), saída e quantidade de amostras (uint32),
seguidos de (x, y, z, tempo) em µm/s, quatro Float32 por amostra.
O manifesto registra os hashes exatos do bruto, proveniência e auditoria,
e informa tamanho, hash, quantidade de Upros e de amostras de cada bloco.
A transformação (X, Z, −Y) e a reflexão do lado usam o atlas oficial.
