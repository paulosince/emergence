#!/usr/bin/env bash
set -euo pipefail
# S665: corrigir três hashes CONTINUO para os valores legados
# efetivamente emitidos nos logs originais (não alterar os brutos):
# S592 job 164415167207; S610 job 164439213794; S622 job 164453732139.
# No S656 a reconstrução bruta S592 já passou, mas a verificação
# do arquivo continuo utilizava referência incorreta; abstermo-nos
# da comparação não seria aceitável.
# Reconstrução determinística de checkpoints de controle, sem
# credenciais, banco, artefato público ou rodada oficial.
ROOT="$RUNNER_TEMP/s656-replay"
mkdir -p "$ROOT"
LATEST="$(git rev-parse HEAD)"
export V21_SESSAO_ESTIMULO='61e8957dff640c87b6abe3fa9cb8cab1acd79bbcdb6e8d06dd7eb3fe2997ed9c'
export V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin"
verify(){ 
  # Imprimir somente o hash de controle, nunca o estado.
  local atual
  atual="$(sha256sum "$2" | cut -d' ' -f1)"
  printf 'S665 SHA esperado=%s observado=%s arquivo=%s\n' "$1" "$atual" "$(basename "$2")"
  test "$atual" = "$1"
}
checkout_exact(){
  git fetch --no-tags --depth=1 origin "$1"
  git checkout --detach "$1"
  test "$(git rev-parse HEAD)" = "$1"
  export GITHUB_SHA="$1"
}
input_identity(){
  export V21_SESSAO_VERSAO_ANTIGA="$1" V21_SESSAO_RODADA="$2" V21_SESSAO_CFG="$3"
}
output_identity(){
  export V21_NOVA_RODADA="$1" V21_NOVA_CFG="$2"
}

checkout_exact 9eb33f9f4ee2627e0384e3ffb7564419859f6e0b
unset V21_SESSAO_VERSAO_ANTIGA
mkdir -p "$ROOT/549"
set -o pipefail
d=oficial-rust/ensaios/transducao-v18-rust/hardware
gzip -dc "$d/malha-regional.bin.gz" > "$RUNNER_TEMP/malha-regional.bin"
python3 - <<'PY'
import hashlib, json, os, pathlib
h=pathlib.Path('oficial-rust/ensaios/transducao-v18-rust/hardware')
expected=json.loads((h/'malha-regional-manifesto.json').read_text())['sha256']
actual=hashlib.sha256((pathlib.Path(os.environ['RUNNER_TEMP'])/'malha-regional.bin').read_bytes()).hexdigest()
assert actual == expected
PY
export V21_CHECKPOINT_DIR="$ROOT/549"
export V21_SESSAO_RODADA=00000000000000000000000c5b6eeff6
export V21_SESSAO_CFG=b13fc3d4b5887849baa217a03708220271faac8432cd5f0be0103e243f678397
export V21_SESSAO_ESTIMULO="$( { sha256sum "$d/pressao-fixture.bin"; printf '48000Hz|fixture|silencio:8h|fixture'; } | sha256sum | cut -d' ' -f1)"
V21_REFERENCIA_SEM_MODULACAO=1 V21_UPROS_CONSTITUINTES=1 V21_PICOS_PARTICIPANTES=1 V21_COORTE_CONTIGUA=1 V21_CURVA_AUTOMATICA=1 V21_CURVA_IMOVEL=1 V21_COORTE_CONVERGENCIA_MISTA=1 V21_DIAGNOSTICO_PAREDE_S=300 V21_REFINAR_BASES_CAUSAIS=1 V21_REFINO_POR_ETAPAS=1 V21_CORRELACAO_MATERIAL=1 V21_TERMINAIS_RETIDOS=1 V21_GATE_RIL_REAL=1 V21_MATERIALIZAR_PREFIXO_GATE=1 V21_EMISSAO_DISCO_REAL=1 V21_CRIVO_RECEPTOR_USTR=1 V21_COMPACTAR_GATE=1 V21_ATIVAR_SPP_SEM_RECEPTOR=1 V21_PLANEJAR_TERMINAL_GATE=1 V21_MATERIALIZAR_TERMINAL_GATE=1 V21_EXECUTAR_TERMINAL_GATE=1 V21_INVENTARIO_PROCURA_GATE=1 V21_TERMINAIS_GATE_CONCORRENTES=1 V21_AUDITAR_TODAS_PROCURA=1 V21_EXPIRAR_GATE_SEPARADO=1 V21_LIMITE_IDA_CONCORRENTE=1 V21_GUARDAR_FRONTEIRA_PROCURA=1 V21_COTAS_RESPOSTA_TODAS=1 V21_EXPIRAR_IDA_CONCORRENTE=1 V21_INVENTARIO_MAGNITUDES=1 V21_JANELAS_GATE_REAL=1 V21_AVANCAR_JANELA_GATE=1 V21_VENCER_JANELA_GATE=1 V21_PREFIXO_JANELA_GATE=1 V21_CONSUMIR_PONTAS_JANELA=1 V21_CONCORRENCIA_NASCIMENTO=1 V21_PUBLICAR_PRIMEIRA_CAMADA=1 V21_PREFIXO_BROTAMENTO=1 V21_AUDITAR_PROCURA_SEGUINTE=1 V21_RESOLVER_REPETICAO_BROTO=1 V21_AVANCAR_REPETICOES=1 V21_DEMANDA_DISTINTA_BROTO=1 V21_GEOMETRIA_DEMANDA_DISTINTA=1 V21_ADMITIR_SEGUNDO_BROTO=1 V21_PREFIXOS_SIMULTANEOS=1 V21_JANELAS_MULTIBROTOS=1 V21_CONTINUAR_MULTIBROTOS=1 V21_DIAG_MULTIBROTO=1 V21_AUDITAR_PREFIXO_TRILHOS=1 V21_PRIMEIRO_NOVO_TERMINAL=1 V21_PUBLICAR_ATE_NOVO_TERMINAL=1 V21_EMITIR_NOVO_TERMINAL_BROTOS=1 V21_PROXIMA_FRONTEIRA_BROTOS=1 V21_EXECUTAR_FRONTEIRA_BROTOS=1 V21_CHECKPOINT_FRONTEIRA_REAL=1 V21_TETO_OBSERVACAO_GATE_S=180 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s229 -- --nocapture | tee "$RUNNER_TEMP/s549-auditoria.log"
grep -q 'S545 referência após expiração real preservada' "$RUNNER_TEMP/s549-auditoria.log"
V21_RESTAURAR_FRONTEIRA_REAL=1 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s545_retomar_fronteira_real -- --nocapture | tee -a "$RUNNER_TEMP/s549-auditoria.log"
grep -q 'S545 restaurado pacote ativo' "$RUNNER_TEMP/s549-auditoria.log"
cmp "$V21_CHECKPOINT_DIR/continuo.bin" "$V21_CHECKPOINT_DIR/retomado.bin"
sha256sum "$V21_CHECKPOINT_DIR/"{agenda,continuo,retomado}.bin

verify 85b75b31fe099b09f2b8a5863fd533b1e0e43a5f93eb41c6c000bc1ab28ee4bc "$ROOT/549/agenda.bin"
verify 85fa9fa82ae20f5fd937ac579d3e05b4e66528eaef1fdcbd92ea3b07e9dedf32 "$ROOT/549/continuo.bin"
echo 'S656 S549 reconstruído exatamente sem Neon'

checkout_exact 8abdef66502c3ba2b35b55276206f3820f52aa33
input_identity 9eb33f9f4ee2627e0384e3ffb7564419859f6e0b 00000000000000000000000c5b6eeff6 b13fc3d4b5887849baa217a03708220271faac8432cd5f0be0103e243f678397
output_identity 00000000000000000000000c5c356958 e2aac2636951ef0081f50817a24380f7d89d99e5e03009a7e60d43cd03b89938
export V21_CHECKPOINT_DIR="$ROOT/576"
mkdir -p "$V21_CHECKPOINT_DIR"
cp "$ROOT/549/continuo.bin" "$V21_CHECKPOINT_DIR/retomado.bin"
V21_CONTINUAR_TRECHO_PRIVADO=1 V21_PREFIXO_LOCAL_CERTIFICADO=1 V21_USAR_PREFIXO_INCREMENTAL=1 V21_USAR_INDICE_LIMITE=1 V21_RESOLVER_JANELA_POSTERIOR=1 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s576_continuar_em_trecho -- --nocapture
verify 53ff2a696f8fda3ee06df04baaacba97d485213c204ced5adc01431852df39d3 "$V21_CHECKPOINT_DIR/nova.bin"
verify 110f37c89b992c4289b0c2668f82d504e57b1db180144c75f4850733f0e5c77e "$V21_CHECKPOINT_DIR/continuo.bin"
echo 'S656 S576 reconstruído exatamente'
rm -rf "$ROOT/549"
# Manter só o novo estado necessário; os checkpoints Neon não são alterados.
rm -f "$V21_CHECKPOINT_DIR/nova_legado.bin" "$V21_CHECKPOINT_DIR/continuo.bin" "$V21_CHECKPOINT_DIR/verificar_ancora.bin"

checkout_exact 18a55abb23ede62e1e06df33512fa633e62981cf
input_identity 8abdef66502c3ba2b35b55276206f3820f52aa33 00000000000000000000000c5c356958 e2aac2636951ef0081f50817a24380f7d89d99e5e03009a7e60d43cd03b89938
output_identity 00000000000000000000000c5c584121 ac0bdcdda752822cf4bc55d8a93f2bf2da57ec9d2c50b4118d6ec22afe9b6b66
export V21_CHECKPOINT_DIR="$ROOT/578"
mkdir -p "$V21_CHECKPOINT_DIR"
cp "$ROOT/576/nova.bin" "$V21_CHECKPOINT_DIR/ancora.bin"
V21_CONTINUAR_TRECHO_S578=1 V21_PREFIXO_LOCAL_CERTIFICADO=1 V21_USAR_PREFIXO_INCREMENTAL=1 V21_USAR_INDICE_LIMITE=1 V21_RESOLVER_JANELA_POSTERIOR=1 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s578_continuar_em_trecho -- --nocapture
verify 84d109d99dfac603e6db04999fc923bc7bfef5a7f350c66ed6b930109a018e28 "$V21_CHECKPOINT_DIR/nova.bin"
verify 28d27e2582e018bf88e223c1595a6bc17e366d6cb1a87a915e7c4e38da0ba161 "$V21_CHECKPOINT_DIR/continuo.bin"
echo 'S656 S578 reconstruído exatamente'
rm -rf "$ROOT/576"
# Manter só o novo estado necessário; os checkpoints Neon não são alterados.
rm -f "$V21_CHECKPOINT_DIR/nova_legado.bin" "$V21_CHECKPOINT_DIR/continuo.bin" "$V21_CHECKPOINT_DIR/verificar_ancora.bin"

checkout_exact 0c0b9714ae8bd401fa6d460ebfcd499e79175d96
input_identity 18a55abb23ede62e1e06df33512fa633e62981cf 00000000000000000000000c5c584121 ac0bdcdda752822cf4bc55d8a93f2bf2da57ec9d2c50b4118d6ec22afe9b6b66
output_identity 00000000000000000000000c5c84291f 98e274cc56c89401f91c7207850854715d057608ea81d0c18caa65fa107f12a4
export V21_CHECKPOINT_DIR="$ROOT/583"
mkdir -p "$V21_CHECKPOINT_DIR"
cp "$ROOT/578/nova.bin" "$V21_CHECKPOINT_DIR/ancora.bin"
V21_CONTINUAR_TRECHO_S583=1 V21_PREFIXO_LOCAL_CERTIFICADO=1 V21_USAR_PREFIXO_INCREMENTAL=1 V21_USAR_INDICE_LIMITE=1 V21_RESOLVER_JANELA_POSTERIOR=1 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s583_continuar_em_trecho -- --nocapture
verify 07052279969c7812706271bd32cb2c0be2f6ea4a832f5900a2f8980459d94697 "$V21_CHECKPOINT_DIR/nova.bin"
verify 3ed2d1532e818a2909d42d9214c98ea1eccde782ab19e54df9b7e7a39d26d30d "$V21_CHECKPOINT_DIR/continuo.bin"
echo 'S656 S583 reconstruído exatamente'
rm -rf "$ROOT/578"
# Manter só o novo estado necessário; os checkpoints Neon não são alterados.
rm -f "$V21_CHECKPOINT_DIR/nova_legado.bin" "$V21_CHECKPOINT_DIR/continuo.bin" "$V21_CHECKPOINT_DIR/verificar_ancora.bin"

checkout_exact 50b953609305e6089d06cdee31fdf6a855e94971
input_identity 0c0b9714ae8bd401fa6d460ebfcd499e79175d96 00000000000000000000000c5c84291f 98e274cc56c89401f91c7207850854715d057608ea81d0c18caa65fa107f12a4
output_identity 00000000000000000000000c5cb6cf48 196ecd9d61f55f7fa29ddab69be105b054adc9257eec28e7cfe50f308ccf1bd6
export V21_CHECKPOINT_DIR="$ROOT/592"
mkdir -p "$V21_CHECKPOINT_DIR"
cp "$ROOT/583/nova.bin" "$V21_CHECKPOINT_DIR/ancora.bin"
V21_CONTINUAR_TRECHO_S592=1 V21_S591_RETER_PREFIXO=1 V21_PREFIXO_LOCAL_CERTIFICADO=1 V21_USAR_PREFIXO_INCREMENTAL=1 V21_USAR_INDICE_LIMITE=1 V21_RESOLVER_JANELA_POSTERIOR=1 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s592_continuar_em_trecho -- --nocapture
verify 9bdf0e6df4fc39265c8ec4c893c6d01fbfa37b7ca7cd86d464139d146981fc19 "$V21_CHECKPOINT_DIR/nova.bin"
verify fa448344ba968291755e5c5e78e189cbb6ec24b9b9a2ab31e95d39b8c32dd2c2 "$V21_CHECKPOINT_DIR/continuo.bin"
echo 'S656 S592 reconstruído exatamente'
rm -rf "$ROOT/583"
# Manter só o novo estado necessário; os checkpoints Neon não são alterados.
rm -f "$V21_CHECKPOINT_DIR/nova_legado.bin" "$V21_CHECKPOINT_DIR/continuo.bin" "$V21_CHECKPOINT_DIR/verificar_ancora.bin"

checkout_exact 0b9c7b88360c37655babcc55e41283841f18e254
input_identity 50b953609305e6089d06cdee31fdf6a855e94971 00000000000000000000000c5cb6cf48 196ecd9d61f55f7fa29ddab69be105b054adc9257eec28e7cfe50f308ccf1bd6
output_identity 00000000000000000000000c5d2be3ad 6cc7636af9c807fac3135b5afab0d430109c83214043081ac6360986e7161748
export V21_CHECKPOINT_DIR="$ROOT/610"
mkdir -p "$V21_CHECKPOINT_DIR"
cp "$ROOT/592/nova.bin" "$V21_CHECKPOINT_DIR/ancora.bin"
V21_CONTINUAR_TRECHO_S610=1 V21_S607_RENOVAR_COTAS=1 V21_S605_COTAS_TERMINAL=1 V21_S591_RETER_PREFIXO=1 V21_PREFIXO_LOCAL_CERTIFICADO=1 V21_USAR_PREFIXO_INCREMENTAL=1 V21_USAR_INDICE_LIMITE=1 V21_RESOLVER_JANELA_POSTERIOR=1 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s610_continuar_em_trecho -- --nocapture
verify 67ab28b7becf550cad9d2bee12cbb51acfa893cc47025512c013e7e5e324f206 "$V21_CHECKPOINT_DIR/nova.bin"
verify d892ad65f464d2e3587ef4601c64d3b0681262e608a1fbf1cdf7d532c204dd09 "$V21_CHECKPOINT_DIR/continuo.bin"
echo 'S656 S610 reconstruído exatamente'
rm -rf "$ROOT/592"
# Manter só o novo estado necessário; os checkpoints Neon não são alterados.
rm -f "$V21_CHECKPOINT_DIR/nova_legado.bin" "$V21_CHECKPOINT_DIR/continuo.bin" "$V21_CHECKPOINT_DIR/verificar_ancora.bin"

checkout_exact 4474cb549b0178b34ee21bc7543a35cf6d0fb4c5
input_identity 0b9c7b88360c37655babcc55e41283841f18e254 00000000000000000000000c5d2be3ad 6cc7636af9c807fac3135b5afab0d430109c83214043081ac6360986e7161748
output_identity 00000000000000000000000c5d73a220 1987fcc27f5f9ab61bf83290fb3219a40437c1e7b4e5edbddef811e367281967
export V21_CHECKPOINT_DIR="$ROOT/622"
mkdir -p "$V21_CHECKPOINT_DIR"
cp "$ROOT/610/nova.bin" "$V21_CHECKPOINT_DIR/ancora.bin"
V21_CONTINUAR_TRECHO_S622=1 V21_S612_REUSAR_VISITAS=1 V21_S607_RENOVAR_COTAS=1 V21_S605_COTAS_TERMINAL=1 V21_S591_RETER_PREFIXO=1 V21_PREFIXO_LOCAL_CERTIFICADO=1 V21_USAR_PREFIXO_INCREMENTAL=1 V21_USAR_INDICE_LIMITE=1 V21_RESOLVER_JANELA_POSTERIOR=1 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s622_continuar_em_trecho -- --nocapture
verify 204ea981c90b0990862467131ab41e9d2a5c284a7274c88228e58ba99136832a "$V21_CHECKPOINT_DIR/nova.bin"
verify 321191435e8a6bcf0208ed34aa5376e8983ad2645d73a5c956973dc85cf4df4d "$V21_CHECKPOINT_DIR/continuo.bin"
echo 'S656 S622 reconstruído exatamente'
rm -rf "$ROOT/610"
# Manter só o novo estado necessário; os checkpoints Neon não são alterados.
rm -f "$V21_CHECKPOINT_DIR/nova_legado.bin" "$V21_CHECKPOINT_DIR/continuo.bin" "$V21_CHECKPOINT_DIR/verificar_ancora.bin"

checkout_exact 446d9673e53547672283666e18f3e8ef9c269031
input_identity 4474cb549b0178b34ee21bc7543a35cf6d0fb4c5 00000000000000000000000c5d73a220 1987fcc27f5f9ab61bf83290fb3219a40437c1e7b4e5edbddef811e367281967
output_identity 00000000000000000000000c5dfda426 04d41eece7636521c9319c6d89c0aa0b08d69cad392075d637f5bcdd8cfa2326
export V21_CHECKPOINT_DIR="$ROOT/636"
mkdir -p "$V21_CHECKPOINT_DIR"
cp "$ROOT/622/nova.bin" "$V21_CHECKPOINT_DIR/nova.bin"
V21_S630_MODO=incremental V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s630_trecho_sem_receptor -- --nocapture
verify ee0dce0106a2aaad8a95ebdbefc56186b72f8b668c2f7ad559bcdd51e026ccd4 "$V21_CHECKPOINT_DIR/s630-incremental.bin"
V21_S634_MODO=incremental V21_S634_JANELA_COTA_EXATA=1 V21_S612_REUSAR_VISITAS=1 V21_S607_RENOVAR_COTAS=1 V21_S605_COTAS_TERMINAL=1 V21_S591_RETER_PREFIXO=1 V21_PREFIXO_LOCAL_CERTIFICADO=1 V21_USAR_PREFIXO_INCREMENTAL=1 V21_USAR_INDICE_LIMITE=1 V21_RESOLVER_JANELA_POSTERIOR=1 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s634_resolver_janela_exata -- --nocapture
verify da8d57da5d484ee29b21f9b31bc55b4aab0b88162e5ca268518ad84a99618de4 "$V21_CHECKPOINT_DIR/s634-incremental.bin"
V21_S635_MODO=prova V21_S634_JANELA_COTA_EXATA=1 V21_S612_REUSAR_VISITAS=1 V21_S607_RENOVAR_COTAS=1 V21_S605_COTAS_TERMINAL=1 V21_S591_RETER_PREFIXO=1 V21_PREFIXO_LOCAL_CERTIFICADO=1 V21_USAR_PREFIXO_INCREMENTAL=1 V21_USAR_INDICE_LIMITE=1 V21_RESOLVER_JANELA_POSTERIOR=1 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s635_setimo_broto -- --nocapture
verify 90d3b6dcb5e07714052bc1d0a974e83dcb562fb34bff8e168128afc2ef672c14 "$V21_CHECKPOINT_DIR/s635-estado.bin"
V21_S636_MODO=salvar V21_S634_JANELA_COTA_EXATA=1 V21_S612_REUSAR_VISITAS=1 V21_S607_RENOVAR_COTAS=1 V21_S605_COTAS_TERMINAL=1 V21_S591_RETER_PREFIXO=1 V21_PREFIXO_LOCAL_CERTIFICADO=1 V21_USAR_PREFIXO_INCREMENTAL=1 V21_USAR_INDICE_LIMITE=1 V21_RESOLVER_JANELA_POSTERIOR=1 V21_MALHA_SNAPSHOT_LEITURA="$RUNNER_TEMP/malha-regional.bin" cargo test --locked --release --manifest-path oficial-rust/backend/core/Cargo.toml --features certificacao-numerica --lib s636_checkpoint_nova_janela -- --nocapture
verify 40827334b75692cfa3e96260369316c3ce66b2ef1d41197b81ff50c125111a60 "$V21_CHECKPOINT_DIR/nova636.bin"
verify b5c0f821dd60235674736f2dabdd29362f6b8b32b65edcd1a5ec66c2ea6ef377 "$V21_CHECKPOINT_DIR/continuo636.bin"
echo 'S656 S636 reconstruído exatamente, zero Neon'
rm -rf "$ROOT/622"
checkout_exact "$LATEST"
