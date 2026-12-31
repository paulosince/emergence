import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import {carregar, decidir, enderecoDeVolta, ESTADO, SDK_URL} from "../acesso.mjs";

const dados = JSON.parse(fs.readFileSync(new URL("../dados.json", import.meta.url)));

// SDK falso: mesma forma de createClient(url).auth / .schema().rpc() do @neon/neon-js.
function sdkFalso({sessao = null, resposta = {data: null, error: null}, falhaImport = false} = {}) {
  const chamadas = [];
  const importar = async url => {
    chamadas.push(["import", url]);
    if (falhaImport) throw new Error("sem rede");
    return {createClient: base => {
      chamadas.push(["createClient", base]);
      return {
        auth: {getSession: async () => ({data: sessao})},
        schema: nome => ({rpc: async fn => { chamadas.push(["rpc", nome, fn]); return resposta; }})
      };
    }};
  };
  return {importar, chamadas};
}

test("decidir: sem sessão pede login", () => {
  assert.equal(decidir({sessao: null}).estado, ESTADO.entrar);
});

test("decidir: sessão sem dados (banco negou) é acesso negado", () => {
  const sessao = {session: {}, user: {email: "x@example.com"}};
  assert.equal(decidir({sessao, dados: null}).estado, ESTADO.negado);
  assert.equal(decidir({sessao, dados: {panels: [], editions: []}}).estado, ESTADO.negado);
});

test("decidir: sessão e dados completos liberam", () => {
  const r = decidir({sessao: {session: {}}, dados});
  assert.equal(r.estado, ESTADO.liberado);
  assert.equal(r.dados, dados);
});

test("decidir: erro vira estado de erro", () => {
  assert.equal(decidir({erro: new Error("x")}).estado, ESTADO.erro);
});

test("enderecoDeVolta tira só o fragmento", () => {
  assert.equal(enderecoDeVolta("https://paulosince.github.io/emergence/atlas-v21/?edicao=a#cubo"),
    "https://paulosince.github.io/emergence/atlas-v21/?edicao=a");
});

test("carregar: sem sessão não consulta o banco", async () => {
  const {importar, chamadas} = sdkFalso();
  const r = await carregar({importar});
  assert.equal(r.estado, ESTADO.entrar);
  assert.ok(!chamadas.some(c => c[0] === "rpc"));
  assert.deepEqual(chamadas[0], ["import", SDK_URL]);
});

test("carregar: com sessão chama atlas.carregar e libera", async () => {
  const sessao = {session: {token: "t"}, user: {email: "paulo.silva.research@gmail.com"}};
  const {importar, chamadas} = sdkFalso({sessao, resposta: {data: dados, error: null}});
  const r = await carregar({importar});
  assert.equal(r.estado, ESTADO.liberado);
  assert.equal(r.email, "paulo.silva.research@gmail.com");
  assert.ok(chamadas.some(c => c[0] === "rpc" && c[1] === "atlas" && c[2] === "carregar"));
});

test("carregar: falha de rede vira erro, sem lançar", async () => {
  const r = await carregar({importar: sdkFalso({falhaImport: true}).importar});
  assert.equal(r.estado, ESTADO.erro);
});
