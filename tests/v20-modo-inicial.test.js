import test from "node:test";
import assert from "node:assert/strict";
import {modoV20} from "../bancada-v20/modo-v20.js";

const mode=q=>modoV20(new URLSearchParams(q));
test("V20 opens the anatomical atlas without loading a replay or transduction",()=>{
  for(const query of ["","v=base-anatomica1","mapa=sdom","sala=unknown"]){
    assert(Object.values(mode(query)).every(v=>v===false),query);
  }
});
test("previous recorded experiments remain opt-in",()=>{
  assert(mode("sala=minuto").minutoRequested);
  assert(mode("sala=minuto").growthRequested);
  assert(mode("sala=1").growthRequested);
  assert(!mode("sala=1").minutoRequested);
  assert(mode("crescimento=1").growthRequested);
  assert(mode("piloto=vm").pilotRequested);
  assert(mode("transducao=1").onlyTransduction);
  for(const variant of ["colisao","tateio","1","historico"]){
    const m=mode("exploracao="+variant+"&sala=minuto");
    assert(m.explorationRequested);
    assert(!m.growthRequested);
    assert(!m.pilotRequested);
  }
});
