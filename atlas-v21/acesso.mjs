// Acesso ao atlas: login Google (Neon Auth) e leitura dos dados no PostgreSQL (Data API).
// Mesmo esquema do IoViaggio. Os endereços abaixo são públicos por natureza;
// quem decide o acesso é o banco (permissões por linha), não esta página.
export const NEON_URL = "https://ep-damp-frog-bli8rriw.c-17.us-east-1.aws.neon.tech/atlas";
export const SDK_URL = "https://cdn.jsdelivr.net/npm/@neon/neon-js@0.10.5/+esm";

// Estados que a página mostra (body[data-acesso]).
export const ESTADO = Object.freeze({
  verificando: "verificando",
  entrar: "entrar",
  negado: "negado",
  liberado: "liberado",
  erro: "erro"
});

// Endereço de volta depois do Google: a mesma página, sem o fragmento.
export function enderecoDeVolta(href) {
  const url = new URL(href);
  url.hash = "";
  return url.href;
}

// Decide o estado a partir da sessão e da resposta do banco. Pura, testável sem rede.
export function decidir({sessao, dados, erro}) {
  if (erro) return {estado: ESTADO.erro, dados: null};
  if (!sessao) return {estado: ESTADO.entrar, dados: null};
  if (!dados || !Array.isArray(dados.panels) || !Array.isArray(dados.editions) || !dados.editions.length)
    return {estado: ESTADO.negado, dados: null};
  return {estado: ESTADO.liberado, dados};
}

// Um cliente por forma de importar (no navegador, sempre a mesma).
const importarPadrao = url => import(url);
const clientes = new WeakMap();
function cliente(importar) {
  if (!clientes.has(importar)) clientes.set(importar, importar(SDK_URL)
    .then(({createClient}) => createClient(NEON_URL))
    .catch(error => { clientes.delete(importar); throw error; }));
  return clientes.get(importar);
}

// Lê a sessão e, se houver, os dados. Nunca lança: erros viram o estado "erro".
export async function carregar({importar = importarPadrao} = {}) {
  try {
    const c = await cliente(importar);
    const {data: sessao} = await c.auth.getSession();
    if (!sessao?.session) return {...decidir({sessao: null}), email: null};
    const {data: dados, error} = await c.schema("atlas").rpc("carregar");
    if (error) throw error;
    return {...decidir({sessao, dados}), email: sessao.user?.email ?? null};
  } catch (error) {
    console.error(error);
    return {...decidir({erro: error}), email: null};
  }
}

export async function entrarComGoogle({importar = importarPadrao, href = location.href} = {}) {
  const c = await cliente(importar);
  await c.auth.signIn.social({provider: "google", callbackURL: enderecoDeVolta(href)});
}

export async function sair({importar = importarPadrao} = {}) {
  const c = await cliente(importar);
  await c.auth.signOut();
}
