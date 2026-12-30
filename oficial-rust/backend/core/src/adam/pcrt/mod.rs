//! PCRT candidata, separada da dinâmica de acesso.
//! Recebe apenas eventos locais efetivamente disponibilizados pelo
//! mecanismo físico. Não usa o observador, o corpus ou o cubo como
//! classificador, não instala representações.
pub mod grupos_locais;

/// S184: dispersão candidata dos sinais de plasticidade, distinta de trilhos e marca.
pub mod dispersao;

/// S198: identidade regional e fonte original das marcas de plasticidade.
pub mod catalogo_sinais;

/// S211: carta relacional RIL sobre marcas locais ainda vigentes.
pub mod ril_marcas_locais;

/// S214: busca constitutiva com prova de ausência e prazo separado.
pub mod busca_constitutiva;

/// S222: aceite temporal e estabilidade segundo calibrações aprovadas.
pub mod estabilidade;

/// S223: feedback vinculado às incidências realmente consumidas.
pub mod feedback_descarga;

/// S230: disco terminal inteiro e busca de face emissora.
pub mod disco_terminal;

/// S241: prova isolada de propriedades invariantes de intervalos; não ligada à agenda.
pub mod intervalo_causal;
