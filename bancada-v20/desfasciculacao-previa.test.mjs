import test from "node:test";
import assert from "node:assert/strict";
import {exemploDesfasciculacao,pontoCubico} from "./desfasciculacao-previa-modelo.mjs";
for(const [modo,esperado] of [["cpros",[0,4,16,64]],["upros",[0,4,20,100,445]]]){
  test(`${modo}: preserva o teto por nível e o total do desenho`,()=>{
    const ex=exemploDesfasciculacao(modo);
    assert.deepEqual(ex.contagens,esperado);
    assert.equal(ex.canos.filter(x=>x.folha).length,esperado.at(-1));
    for(const x of ex.canos){
      assert.ok(x.ponta>0&&x.base>x.ponta);
      assert.deepEqual(pontoCubico(x.controles,0),x.controles[0]);
      assert.deepEqual(pontoCubico(x.controles,1),x.controles.at(-1));
    }
  });
}
