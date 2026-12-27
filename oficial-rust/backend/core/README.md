# Core oficial · etapa inicial

O pacote contém réguas e relógios de conversão inteira, os tipos de posição em voxels inteiros e instante em femtossegundos, e um estado inicial de universo com relógio. Um avanço explícito só aceita tempos não anteriores ao atual; erro é retornado em caso de regressão ou estouro. Esse relógio **não é um escalonador** e não verifica eventos pendentes.

As [réguas e relógios](src/medidas.rs) convertem medidas inteiras de várias escalas com verificação de capacidade; leituras retornam quociente e resto na unidade fundamental. Por enquanto coordenadas de voxel ainda usam `i64`; conversões incompatíveis falham explicitamente. A capacidade global e seu endereçamento continuam em discussão.

A posição identifica um voxel por índices inteiros; esta etapa não define como objetos ocupam voxels nem como volumes se tocam. `i64` limita a faixa representável, não determina uma borda física. Não há alocação de todos os voxels.

Na nuvem, o workflow [core-oficial-rust](../../../.github/workflows/core-oficial-rust.yml) executa os testes. Nenhum experimento científico integrado é executado.
