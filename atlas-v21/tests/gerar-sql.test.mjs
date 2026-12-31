import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import {gerarSql, literal} from "../db/gerar-sql.mjs";

const dados = JSON.parse(fs.readFileSync(new URL("./fixture.json", import.meta.url)));

test("literal usa uma marca que não aparece no texto", () => {
  const texto = "a $x$ b $j0$ c";
  const l = literal(texto);
  const tag = l.slice(0, l.indexOf("$", 1) + 1);
  assert.ok(l.startsWith(tag) && l.endsWith(tag));
  assert.equal(l.slice(tag.length, -tag.length), texto);
  assert.ok(!texto.includes(tag));
});

test("gerarSql: uma transação, uma linha por painel e por edição, na ordem do arquivo", () => {
  const sql = gerarSql(dados).trim().split("\n");
  assert.equal(sql[0], "begin;");
  assert.equal(sql.at(-1), "commit;");
  assert.equal(sql.filter(l => l.startsWith("insert into atlas.painel")).length, dados.panels.length);
  const edicoes = sql.filter(l => l.startsWith("insert into atlas.edicao"));
  assert.equal(edicoes.length, dados.editions.length);
  edicoes.forEach((l, i) => assert.ok(l.includes(`, ${i}, `)));
});

test("gerarSql: cada conteúdo volta idêntico ao painel original", () => {
  const sql = gerarSql(dados);
  for (const p of dados.panels) {
    const linha = sql.split("\n").find(l => l.startsWith("insert into atlas.painel") && l.includes(JSON.stringify(p)));
    assert.ok(linha, p.id);
  }
});
