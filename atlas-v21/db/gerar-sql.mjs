// Gera o SQL que copia dados.json para o PostgreSQL (Neon), numa transação só.
// Uso: node atlas-v21/db/gerar-sql.mjs [caminho/do/dados.json] | psql "$ATLAS_DATABASE_URL"
// O banco fica igual ao arquivo: painéis e edições que saíram do arquivo saem do banco.
import fs from "node:fs";
import crypto from "node:crypto";
import {fileURLToPath} from "node:url";

// Texto literal em SQL com uma marca $tag$ que não aparece no conteúdo.
export function literal(texto) {
  let tag;
  do tag = "j" + crypto.randomBytes(6).toString("hex"); while (texto.includes("$" + tag + "$"));
  return `$${tag}$${texto}$${tag}$`;
}

export function gerarSql(data) {
  const {project, author, program, defaultEdition, editions, panels} = data;
  const linhas = [
    "begin;",
    "delete from atlas.edicao;",
    "delete from atlas.painel;",
    "delete from atlas.atlas;",
    `insert into atlas.atlas (project, author, program, default_edition) values (${[project, author, program, defaultEdition].map(literal).join(", ")});`
  ];
  for (const p of panels) linhas.push(`insert into atlas.painel (id, conteudo) values (${literal(p.id)}, ${literal(JSON.stringify(p))}::jsonb);`);
  editions.forEach((ed, i) => linhas.push(`insert into atlas.edicao (id, ordem, conteudo) values (${literal(ed.id)}, ${i}, ${literal(JSON.stringify(ed))}::jsonb);`));
  linhas.push("commit;");
  return linhas.join("\n") + "\n";
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const caminho = process.argv[2] ?? new URL("../dados.json", import.meta.url);
  process.stdout.write(gerarSql(JSON.parse(fs.readFileSync(caminho, "utf8"))));
}
