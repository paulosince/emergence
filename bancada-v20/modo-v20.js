// The anatomical base is the default. Recorded experiments require an explicit query.
export function modoV20(params){
  const exploracao=params.get("exploracao");
  const collisionRequested=exploracao==="colisao";
  const tactileRequested=exploracao==="tateio";
  const correctedRequested=exploracao==="1";
  const historicRequested=exploracao==="historico";
  const explorationRequested=collisionRequested||tactileRequested||correctedRequested||historicRequested;
  const pilotRequested=!explorationRequested&&params.get("piloto")==="vm";
  const salaMode=params.get("sala");
  const available=!explorationRequested&&!pilotRequested;
  const minutoRequested=available&&salaMode==="minuto";
  const salaRequested=available&&(minutoRequested||salaMode==="1");
  const growthRequested=available&&(salaRequested||params.get("crescimento")==="1");
  const onlyTransduction=available&&!growthRequested&&params.get("transducao")==="1";
  return {collisionRequested,tactileRequested,correctedRequested,historicRequested,explorationRequested,
    pilotRequested,minutoRequested,salaRequested,growthRequested,onlyTransduction};
}
