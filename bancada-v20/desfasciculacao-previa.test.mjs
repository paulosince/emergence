import test from "node:test";
import assert from "node:assert/strict";
import {exemploDesfasciculacao,pontoCubico,pontoCano} from "./desfasciculacao-previa-modelo.mjs";
for(const [modo,esperado] of [["cpros",[0,4,16,64]],["upros",[0,7,56,445]]]){
  test(`${modo}: preserva o teto por nível e o total do desenho`,()=>{
    const ex=exemploDesfasciculacao(modo);
    assert.deepEqual(ex.contagens,esperado);
    assert.deepEqual(ex.capacidadePorNivel,modo==="upros"?[7,56,448]:[4,16,64]);
    assert.equal(ex.canos.filter(x=>x.folha).length,esperado.at(-1));
    for(const x of ex.canos){
      assert.ok(x.ponta>0&&x.base>x.ponta);
      assert.deepEqual(pontoCubico(x.controles,0),x.controles[0]);
      assert.deepEqual(pontoCubico(x.controles,1),x.controles.at(-1));
      assert.deepEqual(pontoCano(x,0),x.controles[0]);
      assert.deepEqual(pontoCano(x,1),x.controles.at(-1));
      if(x.lado.some(Boolean))assert.notDeepEqual(pontoCano(x,.3),pontoCubico(x.controles,.3));
    }
  });
}
