-- Atlas V21 do EMERGENCE: dados no PostgreSQL (Neon), leitura só com login Google liberado.
-- Projeto Neon: emergence-atlas · banco: atlas · esquema exposto na Data API: atlas.
-- Mesmo esquema do IoViaggio: Neon Auth (Better Auth) emite o JWT; a Data API repassa
-- as declarações em request.jwt.claims; as permissões por linha (RLS) decidem.

create schema if not exists atlas;

-- Quem pode ler. Para abrir o atlas a outra pessoa, acrescente o e-mail aqui.
create table atlas.leitor (
  email text primary key check (email = lower(email))
);

-- Metadados do atlas (uma linha só).
create table atlas.atlas (
  id boolean primary key default true check (id),
  project text not null,
  author text not null,
  program text not null,
  default_edition text not null
);

-- Painéis: o conteúdo de cada painel é o mesmo objeto JSON de antes.
create table atlas.painel (
  id text primary key,
  conteudo jsonb not null check (conteudo->>'id' = id)
);

-- Edições: imutáveis por regra editorial; a ordem dos painéis é a do array.
create table atlas.edicao (
  id text primary key,
  ordem integer not null unique,
  conteudo jsonb not null check (conteudo->>'id' = id)
);

-- Liberado = JWT autenticado do Neon Auth, cujo usuário tem e-mail verificado
-- (o Google verifica) e consta em atlas.leitor. Roda como dono para poder ler
-- neon_auth."user", que o papel authenticated não enxerga.
create or replace function atlas.acesso_liberado() returns boolean
language sql stable security definer set search_path = '' as $$
  select coalesce(
    (select true
       from neon_auth."user" u
       join atlas.leitor l on l.email = lower(u.email)
      where u.id::text = nullif(current_setting('request.jwt.claims', true), '')::jsonb->>'sub'
        and nullif(current_setting('request.jwt.claims', true), '')::jsonb->>'role' = 'authenticated'
        and u."emailVerified"
        and not coalesce(u.banned, false)),
    false)
$$;

alter table atlas.leitor enable row level security;
alter table atlas.atlas  enable row level security;
alter table atlas.painel enable row level security;
alter table atlas.edicao enable row level security;

create policy atlas_leitura on atlas.atlas  for select to authenticated using (atlas.acesso_liberado());
create policy painel_leitura on atlas.painel for select to authenticated using (atlas.acesso_liberado());
create policy edicao_leitura on atlas.edicao for select to authenticated using (atlas.acesso_liberado());
-- atlas.leitor: sem política, ninguém lê pela Data API.

-- Monta o mesmo formato do antigo dados.json. Roda com as permissões de quem chama,
-- então as políticas acima valem: sem acesso, devolve null.
create or replace function atlas.carregar() returns jsonb
language sql stable security invoker set search_path = '' as $$
  select jsonb_build_object(
    'project', a.project,
    'author', a.author,
    'program', a.program,
    'defaultEdition', a.default_edition,
    'editions', (select coalesce(jsonb_agg(e.conteudo order by e.ordem), '[]') from atlas.edicao e),
    'panels', (select coalesce(jsonb_agg(p.conteudo order by p.id), '[]') from atlas.painel p)
  )
  from atlas.atlas a
$$;

revoke all on all tables in schema atlas from public;
revoke all on function atlas.acesso_liberado() from public;
revoke all on function atlas.carregar() from public;
grant usage on schema atlas to authenticated;
grant select on atlas.atlas, atlas.painel, atlas.edicao to authenticated;
grant execute on function atlas.acesso_liberado() to authenticated;
grant execute on function atlas.carregar() to authenticated;

-- A lista de leitores é configurada exclusivamente no banco de produção, fora do Git.
