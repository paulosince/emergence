# Core oficial · etapa inicial

O pacote contém apenas os tipos de posição em voxels inteiros e instante em femtossegundos, e um estado inicial de universo com relógio. Um avanço explícito só aceita tempos não anteriores ao atual; erro é retornado em caso de regressão ou estouro. Esse relógio **não é um escalonador** e não verifica eventos pendentes.

A posição identifica um voxel por índices inteiros; esta etapa não define como objetos ocupam voxels nem como volumes se tocam. `i64` limita a faixa representável, não determina uma borda física. Não há alocação de todos os voxels.

Na nuvem, o workflow [core-oficial-rust](../../../.github/workflows/core-oficial-rust.yml) executa os testes. Nenhum experimento científico integrado é executado.
